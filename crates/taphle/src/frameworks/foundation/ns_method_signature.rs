/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSMethodSignature`.
//!
//! Resources:
//! - [Type encodings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Articles/ocrtTypeEncodings.html#//apple_ref/doc/uid/TP40008048-CH100)
//! - [Method signatures](https://gcc.gnu.org/onlinedocs/gcc-4.9.0/gcc/Method-signatures.html)

use crate::environment::Environment;
use crate::frameworks::foundation::NSUInteger;
use crate::libc::string::strncpy;
use crate::mem::{ConstPtr, GuestUSize};
use crate::objc::{autorelease, id, objc_classes, ClassExports, HostObject};

/// Size in bytes of a value with this Objective-C type encoding, as the guest
/// lays it out.
///
/// Beware that a struct return of more than 4 bytes does not come back in `r0`
/// at all: it is written through a hidden pointer by `objc_msgSend_stret`.
pub(super) fn type_encoding_size(type_string: &str) -> GuestUSize {
    match type_string.as_bytes().first() {
        Some(b'v') => 0,
        Some(b'c' | b'C' | b'B') => 1,
        Some(b's' | b'S') => 2,
        Some(b'q' | b'Q' | b'd') => 8,
        Some(b'{' | b'(' | b'[') => value_encoding_size(&mut &*type_string),
        // Every remaining encoding tapHLE can see is one guest word: the
        // integer types, float, object, class, selector and every pointer.
        Some(_) => 4,
        None => 0,
    }
}

/// Consume one type encoding from the front of the string, returning its size.
/// Unlike [type_encoding_size] this handles structs, unions and arrays. On
/// 32-bit iOS nothing is aligned to more than 4 bytes.
pub fn value_encoding_size(encoding: &mut &str) -> GuestUSize {
    fn walk(encoding: &mut &str) -> (GuestUSize, GuestUSize) {
        *encoding = encoding.trim_start_matches(['r', 'n', 'N', 'o', 'O', 'R', 'V']);
        let kind = encoding.chars().next();
        match kind {
            Some('{' | '(') => {
                let close = if kind == Some('{') { '}' } else { ')' };
                let body = encoding.find('=').expect("Opaque type in encoding");
                *encoding = &encoding[body + 1..];
                let (mut size, mut align) = (0, 1);
                while !encoding.starts_with(close) {
                    let (s, a) = walk(encoding);
                    align = align.max(a);
                    size = if close == '}' {
                        GuestUSize::next_multiple_of(size, a) + s
                    } else {
                        size.max(s)
                    };
                }
                *encoding = &encoding[1..];
                (size.next_multiple_of(align), align)
            }
            Some('[') => {
                let digits = encoding[1..].find(|c: char| !c.is_ascii_digit()).unwrap();
                let count: GuestUSize = encoding[1..1 + digits].parse().unwrap();
                *encoding = &encoding[1 + digits..];
                let (size, align) = walk(encoding);
                *encoding = &encoding[1..];
                (size * count, align)
            }
            Some('^') => {
                // The pointed-to type is only named, not laid out.
                *encoding = &encoding[1..];
                if encoding.starts_with(['{', '(', '[']) {
                    let mut depth = 0;
                    let end = encoding
                        .find(|c: char| {
                            depth += match c {
                                '{' | '(' | '[' => 1,
                                '}' | ')' | ']' => -1,
                                _ => 0,
                            };
                            depth == 0
                        })
                        .unwrap();
                    *encoding = &encoding[end + 1..];
                } else {
                    walk(encoding);
                }
                (4, 4)
            }
            Some('@') => {
                *encoding = &encoding[1..];
                if let Some(rest) = encoding.strip_prefix('?') {
                    *encoding = rest; // block
                } else if let Some(rest) = encoding.strip_prefix('"') {
                    *encoding = rest.split_once('"').unwrap().1; // class name
                }
                (4, 4)
            }
            Some(_) => {
                let size = type_encoding_size(encoding);
                *encoding = &encoding[1..];
                (size, size.clamp(1, 4))
            }
            None => (0, 1),
        }
    }
    walk(encoding).0
}

struct NSMethodSignatureHostObject {
    return_type: ConstPtr<u8>,
    arg_types: Vec<(ConstPtr<u8>, GuestUSize)>,
}
impl HostObject for NSMethodSignatureHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSMethodSignature: NSObject

+ (id)signatureWithObjCTypes:(ConstPtr<u8>)types {
    let (return_type, arg_types) = parse_signature(env, types);
    let host_object = Box::new(NSMethodSignatureHostObject {
        return_type,
        arg_types,
    });
    let res = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, res)
}

- (NSUInteger)numberOfArguments {
    env.objc.borrow::<NSMethodSignatureHostObject>(this).arg_types.len().try_into().unwrap()
}

- (ConstPtr<u8>)getArgumentTypeAtIndex:(NSUInteger)idx {
    env.objc.borrow::<NSMethodSignatureHostObject>(this).arg_types[idx as usize].0
}

- (ConstPtr<u8>)methodReturnType {
    env.objc.borrow::<NSMethodSignatureHostObject>(this).return_type
}

- (NSUInteger)methodReturnLength {
    let return_type = env.objc.borrow::<NSMethodSignatureHostObject>(this).return_type;
    let return_type = env.mem.cstr_at_utf8(return_type).unwrap().to_string();
    type_encoding_size(&return_type)
}

- (())dealloc {
    let host_obj = env.objc.borrow::<NSMethodSignatureHostObject>(this);
    env.mem.free(host_obj.return_type.cast_mut().cast());
    for (arg_type, _) in &host_obj.arg_types {
        env.mem.free((*arg_type).cast_mut().cast());
    }
    env.objc.dealloc_object(this, &mut env.mem)
}

@end

};

fn parse_signature(
    env: &mut Environment,
    sig: ConstPtr<u8>,
) -> (ConstPtr<u8>, Vec<(ConstPtr<u8>, GuestUSize)>) {
    // first parse return type and total size in bytes
    let (scanned, return_type_idx, total_size) = parse_signature_inner(env, sig);
    let return_type_str: ConstPtr<u8> = env.mem.calloc(return_type_idx + 1).cast().cast_const();
    _ = strncpy(env, return_type_str.cast_mut(), sig, return_type_idx);
    log_dbg!(
        "Return type: '{}'; Total size {} bytes",
        env.mem.cstr_at_utf8(return_type_str).unwrap(),
        total_size
    );
    let mut scan_idx = scanned;
    let mut res = Vec::new();
    loop {
        let c = env.mem.read(sig + scan_idx);
        if c == b'\0' {
            break;
        }
        let (scanned, arg_type_idx, offset) = parse_signature_inner(env, sig + scan_idx);
        let arg_type_str: ConstPtr<u8> = env.mem.calloc(arg_type_idx + 1).cast().cast_const();
        _ = strncpy(env, arg_type_str.cast_mut(), sig + scan_idx, arg_type_idx);
        log_dbg!(
            "Arg {} type '{}' at offset {}",
            res.len(),
            env.mem.cstr_at_utf8(arg_type_str).unwrap(),
            offset
        );
        res.push((arg_type_str, offset));
        scan_idx += scanned;
    }
    (return_type_str, res)
}

fn parse_signature_inner(env: &mut Environment, curr: ConstPtr<u8>) -> (GuestUSize, u32, u32) {
    // One type, then an optional decimal offset.
    let encoding = env.mem.cstr_at_utf8(curr).unwrap();
    let mut rest = encoding;
    value_encoding_size(&mut rest);
    let type_len = encoding.len() - rest.len();
    let digits = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let offset = rest[..digits].parse().unwrap_or(0);
    (
        (type_len + digits).try_into().unwrap(),
        type_len.try_into().unwrap(),
        offset,
    )
}

#[cfg(test)]
mod tests {
    use super::value_encoding_size;

    fn size(encoding: &str) -> u32 {
        let mut rest = encoding;
        let size = value_encoding_size(&mut rest);
        assert_eq!(rest, "", "{encoding:?} was not consumed entirely");
        size
    }

    #[test]
    fn scalars_and_pointers() {
        assert_eq!(size("v"), 0);
        assert_eq!(size("c"), 1);
        assert_eq!(size("f"), 4);
        assert_eq!(size("d"), 8);
        assert_eq!(size("r*"), 4);
        assert_eq!(size("@?"), 4);
        assert_eq!(size("@\"NSString\""), 4);
        assert_eq!(size("^{CGPoint=ff}"), 4);
    }

    #[test]
    fn aggregates() {
        assert_eq!(size("{CGRect={CGPoint=ff}{CGSize=ff}}"), 16);
        assert_eq!(size("{padded=cic}"), 12);
        // Eight-byte values only have four-byte alignment on 32-bit iOS.
        assert_eq!(size("{mixed=cd}"), 12);
        assert_eq!(size("(union=cd)"), 8);
        assert_eq!(size("[3{pair=sc}]"), 12);
    }

    #[test]
    fn stops_after_one_value() {
        let mut rest = "{CGPoint=ff}8@16";
        assert_eq!(value_encoding_size(&mut rest), 8);
        assert_eq!(rest, "8@16");
    }
}
