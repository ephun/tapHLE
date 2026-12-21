/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! The `NSValue` class cluster, including `NSNumber`.

use super::ns_string::{from_rust_ordering, from_rust_string};
use super::{
    _nib_archive_decoder, ns_keyed_unarchiver, NSComparisonResult, NSOrderedSame, NSUInteger,
};
use crate::frameworks::core_animation::ca_transform_3d::CATransform3D;
use crate::frameworks::core_foundation::cf_number::{
    kCFNumberCharType, kCFNumberDoubleType, kCFNumberFloat32Type, kCFNumberFloat64Type,
    kCFNumberFloatType, kCFNumberIntType, kCFNumberLongLongType, kCFNumberSInt16Type,
    kCFNumberSInt32Type, kCFNumberSInt64Type, kCFNumberSInt8Type, kCFNumberShortType, CFNumberType,
};
use crate::frameworks::core_graphics::{CGPoint, CGRect, CGSize};
use crate::frameworks::foundation::ns_keyed_archiver::get_value_to_encode_for_current_key;
use crate::frameworks::foundation::ns_method_signature::value_encoding_size;
use crate::frameworks::foundation::NSInteger;
use crate::mem::{ConstPtr, ConstVoidPtr, MutVoidPtr};
use crate::objc::{
    autorelease, id, msg, msg_class, nil, objc_classes, release, retain, Class, ClassExports,
    HostObject, NSZonePtr,
};
use crate::Environment;
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Default)]
pub struct State {
    objc_type_strings: HashMap<&'static str, ConstPtr<u8>>,
}

#[derive(Debug)]
pub(super) enum NSValueHostObject {
    /// Any other type, from `valueWithBytes:objCType:`: the raw guest bytes.
    Bytes(Vec<u8>),
    CGPoint(CGPoint),
    CGSize(CGSize),
    CGRect(CGRect),
    /// Core Animation's own boxed type. It lives here for the same reason the
    /// CoreGraphics ones do: `NSValue` is where Foundation puts a struct that
    /// has to be an object, and a layer's transform is set through a keyed
    /// animation whose values are exactly this.
    CATransform3D(CATransform3D),
    // NSValue deliberately does not retain this object. This mirrors
    // +valueWithNonretainedObject:, which is used for weak-style references.
    NonretainedObject(id),
}
impl HostObject for NSValueHostObject {}

/// The contents of a value in a form that can be compared and hashed.
fn value_bytes(value: &NSValueHostObject) -> Vec<u8> {
    fn floats(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            // Adding zero makes negative zero equal to zero.
            .flat_map(|value| (value + 0.0).to_le_bytes())
            .collect()
    }
    match value {
        NSValueHostObject::Bytes(bytes) => bytes.clone(),
        NSValueHostObject::NonretainedObject(object) => object.to_bits().to_le_bytes().to_vec(),
        &NSValueHostObject::CGPoint(CGPoint { x, y }) => floats(&[x, y]),
        &NSValueHostObject::CGSize(CGSize { width, height }) => floats(&[width, height]),
        &NSValueHostObject::CGRect(CGRect { origin, size }) => {
            floats(&[origin.x, origin.y, size.width, size.height])
        }
        &NSValueHostObject::CATransform3D(transform) => {
            let elements: [f32; 16] = unsafe { std::mem::transmute(transform) };
            floats(&elements)
        }
    }
}

macro_rules! impl_AsValue {
    ($method_name:tt, $typ:tt) => {
        pub fn $method_name(&self) -> $typ {
            match self {
                // Cast to u8 is needed for float conversions
                NSNumberHostObject::Bool(x) => *x as u8 as _,
                NSNumberHostObject::UnsignedLongLong(x) => *x as _,
                NSNumberHostObject::UnsignedInt(x) => *x as _,
                NSNumberHostObject::Int(x) => *x as _,
                NSNumberHostObject::LongLong(x) => *x as _,
                NSNumberHostObject::Float(x) => *x as _,
                NSNumberHostObject::Double(x) => *x as _,
                NSNumberHostObject::Short(x) => *x as _,
                NSNumberHostObject::UnsignedShort(x) => *x as _,
                NSNumberHostObject::Char(x) => *x as _,
            }
        }
    };
}

#[derive(Debug)]
pub(super) enum NSNumberHostObject {
    Bool(bool),
    UnsignedLongLong(u64),
    UnsignedInt(u32),
    Int(i32), // Also covers Integer and Long since this is a 32-bit platform.
    LongLong(i64),
    Float(f32),
    Double(f64),
    Short(i16),
    UnsignedShort(u16),
    Char(i8),
}
impl HostObject for NSNumberHostObject {}

impl NSNumberHostObject {
    fn objc_type(&self) -> &'static str {
        match self {
            NSNumberHostObject::Bool(_) | NSNumberHostObject::Char(_) => "c",
            NSNumberHostObject::UnsignedLongLong(_) => "Q",
            NSNumberHostObject::UnsignedInt(_) => "I",
            NSNumberHostObject::Int(_) => "i",
            NSNumberHostObject::LongLong(_) => "q",
            NSNumberHostObject::Float(_) => "f",
            NSNumberHostObject::Double(_) => "d",
            NSNumberHostObject::Short(_) => "s",
            NSNumberHostObject::UnsignedShort(_) => "S",
        }
    }
    fn as_bool(&self) -> bool {
        match self {
            NSNumberHostObject::Bool(x) => *x,
            NSNumberHostObject::UnsignedLongLong(x) => *x != 0,
            NSNumberHostObject::UnsignedInt(x) => *x != 0,
            NSNumberHostObject::Int(x) => *x != 0,
            NSNumberHostObject::LongLong(x) => *x != 0,
            NSNumberHostObject::Float(x) => *x != 0.0,
            NSNumberHostObject::Double(x) => *x != 0.0,
            NSNumberHostObject::Short(x) => *x != 0,
            NSNumberHostObject::UnsignedShort(x) => *x != 0,
            NSNumberHostObject::Char(x) => *x != 0,
        }
    }
    fn is_float(&self) -> bool {
        matches!(
            self,
            NSNumberHostObject::Float(_) | NSNumberHostObject::Double(_)
        )
    }
    impl_AsValue!(as_int, i32);
    impl_AsValue!(as_long_long, i64);
    impl_AsValue!(as_unsigned_long_long, u64);
    impl_AsValue!(as_unsigned_int, u32);
    impl_AsValue!(as_float, f32);
    impl_AsValue!(as_double, f64);
    impl_AsValue!(as_short, i16);
    impl_AsValue!(as_unsigned_short, u16);
    impl_AsValue!(as_char, i8);
    impl_AsValue!(as_i128, i128);
}

fn get_objc_type_string(env: &mut Environment, objc_type: &'static str) -> ConstPtr<u8> {
    if let Some(&existing) = env
        .framework_state
        .foundation
        .ns_value
        .objc_type_strings
        .get(objc_type)
    {
        return existing;
    }
    let string = env
        .mem
        .alloc_and_write_cstr(objc_type.as_bytes())
        .cast_const();
    env.framework_state
        .foundation
        .ns_value
        .objc_type_strings
        .insert(objc_type, string);
    string
}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

// NSValue is an abstract class. None of the things it should provide are
// implemented here yet (TODO).
@implementation NSValue: NSObject

+ (id)valueWithPointer:(ConstVoidPtr)ptr {
    // TODO: implement with `value:withObjCType:` instead
    msg_class![env; NSNumber numberWithUnsignedInt:(ptr.to_bits())]
}

+ (id)valueWithBytes:(ConstVoidPtr)bytes objCType:(ConstPtr<u8>)objc_type {
    let encoding = env.mem.cstr_at(objc_type).to_vec();
    if encoding.starts_with(b"{CGPoint=") {
        let value: CGPoint = env.mem.read(bytes.cast());
        return msg![env; this valueWithCGPoint:value];
    } else if encoding.starts_with(b"{CGSize=") {
        let value: CGSize = env.mem.read(bytes.cast());
        return msg![env; this valueWithCGSize:value];
    } else if encoding.starts_with(b"{CGRect=") {
        let value: CGRect = env.mem.read(bytes.cast());
        return msg![env; this valueWithCGRect:value];
    }
    let size = value_encoding_size(&mut std::str::from_utf8(&encoding).unwrap());
    let data = env.mem.bytes_at(bytes.cast(), size).to_vec();
    let host_object = Box::new(NSValueHostObject::Bytes(data));
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}
+ (id)value:(ConstVoidPtr)bytes withObjCType:(ConstPtr<u8>)objc_type {
    msg![env; this valueWithBytes:bytes objCType:objc_type]
}

+ (id)valueWithNonretainedObject:(id)object {
    let host_object = Box::new(NSValueHostObject::NonretainedObject(object));
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}

+ (id)valueWithCGPoint:(CGPoint)value {
    let host_object = Box::new(NSValueHostObject::CGPoint(value));
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}

+ (id)valueWithCGSize:(CGSize)value {
    let host_object = Box::new(NSValueHostObject::CGSize(value));
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}

+ (id)valueWithCGRect:(CGRect)value {
    let host_object = Box::new(NSValueHostObject::CGRect(value));
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}

+ (id)valueWithCATransform3D:(CATransform3D)value {
    let host_object = Box::new(NSValueHostObject::CATransform3D(value));
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}

- (())getValue:(MutVoidPtr)buffer {
    if let NSValueHostObject::Bytes(data) = env.objc.borrow::<NSValueHostObject>(this) {
        let data = data.clone();
        env.mem
            .bytes_at_mut(buffer.cast(), data.len().try_into().unwrap())
            .copy_from_slice(&data);
        return;
    }
    match *env.objc.borrow::<NSValueHostObject>(this) {
        NSValueHostObject::CGPoint(x) => env.mem.write(buffer.cast(), x),
        NSValueHostObject::CGSize(x) => env.mem.write(buffer.cast(), x),
        NSValueHostObject::CGRect(x) => env.mem.write(buffer.cast(), x),
        NSValueHostObject::NonretainedObject(x) => env.mem.write(buffer.cast(), x),
        _ => unimplemented!(),
    }
}

- (CATransform3D)CATransform3DValue {
    let host_object = env.objc.borrow::<NSValueHostObject>(this);
    match host_object {
        NSValueHostObject::CATransform3D(transform) => *transform,
        _ => unimplemented!()
    }
}

- (CGPoint)CGPointValue {
    let host_object = env.objc.borrow::<NSValueHostObject>(this);
    match host_object {
        NSValueHostObject::CGPoint(cg_point) => *cg_point,
        _ => unimplemented!()
    }
}

- (CGSize)CGSizeValue {
    let host_object = env.objc.borrow::<NSValueHostObject>(this);
    match host_object {
        NSValueHostObject::CGSize(cg_size) => *cg_size,
        _ => unimplemented!()
    }
}

- (CGRect)CGRectValue {
    let host_object = env.objc.borrow::<NSValueHostObject>(this);
    match host_object {
        NSValueHostObject::CGRect(cg_rect) => *cg_rect,
        _ => unimplemented!()
    }
}

// The names these have in the macOS version of Foundation. They exist on iOS
// too, if undocumented, and apps use them.
- (CGPoint)pointValue {
    msg![env; this CGPointValue]
}
- (CGSize)sizeValue {
    msg![env; this CGSizeValue]
}
- (CGRect)rectValue {
    msg![env; this CGRectValue]
}

// Values are commonly used as dictionary keys.
- (NSUInteger)hash {
    let bytes = value_bytes(env.objc.borrow::<NSValueHostObject>(this));
    super::hash_helper(&bytes)
}
- (bool)isEqual:(id)other {
    if this == other {
        return true;
    }
    if other == nil {
        return false;
    }
    let class: Class = msg![env; this class];
    let other_class: Class = msg![env; other class];
    if class != other_class {
        return false;
    }
    let value = env.objc.borrow::<NSValueHostObject>(this);
    let other_value = env.objc.borrow::<NSValueHostObject>(other);
    std::mem::discriminant(value) == std::mem::discriminant(other_value)
        && value_bytes(value) == value_bytes(other_value)
}
- (bool)isEqualToValue:(id)other {
    msg![env; this isEqual:other]
}

- (id)nonretainedObjectValue {
    let host_object = env.objc.borrow::<NSValueHostObject>(this);
    match host_object {
        NSValueHostObject::NonretainedObject(object) => *object,
        _ => unimplemented!(),
    }
}

// NSCopying implementation
- (id)copyWithZone:(NSZonePtr)_zone {
    retain(env, this)
}

- (MutVoidPtr)pointerValue {
    if let Some(NSValueHostObject::Bytes(bytes)) = env
        .objc
        .get_host_object(this)
        .and_then(|object| object.as_any().downcast_ref())
    {
        let bytes: [u8; 4] = bytes.as_slice().try_into().unwrap();
        return MutVoidPtr::from_bits(u32::from_le_bytes(bytes));
    }
    let class: Class = msg![env; this class];
    assert!(class == env.objc.get_known_class("NSNumber", &mut env.mem));
    // According to the docs, `If the value object was not created to hold
    // a pointer-sized data item, the result is undefined.`
    let val = msg![env; this unsignedIntValue];
    MutVoidPtr::from_bits(val)
}

@end

// NSNumber is not an abstract class.
@implementation NSNumber: NSValue

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(NSNumberHostObject::Bool(false));
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

+ (id)numberWithBool:(bool)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithBool:value];
    autorelease(env, new)
}

+ (id)numberWithFloat:(f32)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithFloat:value];
    autorelease(env, new)
}

+ (id)numberWithDouble:(f64)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithDouble:value];
    autorelease(env, new)
}

+ (id)numberWithUnsignedInt:(u32)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithUnsignedInt:value];
    autorelease(env, new)
}

+ (id)numberWithInt:(i32)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithInt:value];
    autorelease(env, new)
}

+ (id)numberWithLong:(i32)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithLong:value];
    autorelease(env, new)
}

+ (id)numberWithUnsignedLong:(u32)value {
    // `unsigned long` is 32-bit on the guest ABI, so this is the same storage
    // as `unsigned int`.
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithUnsignedInt:value];
    autorelease(env, new)
}

+ (id)numberWithInteger:(NSInteger)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithInteger:value];
    autorelease(env, new)
}

+ (id)numberWithUnsignedInteger:(NSUInteger)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithUnsignedInteger:value];
    autorelease(env, new)
}

+ (id)numberWithLongLong:(i64)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithLongLong:value];
    autorelease(env, new)
}

+ (id)numberWithUnsignedLongLong:(u64)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithUnsignedLongLong:value];
    autorelease(env, new)
}

+ (id)numberWithShort:(i16)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithShort:value];
    autorelease(env, new)
}

+ (id)numberWithUnsignedShort:(u16)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithUnsignedShort:value];
    autorelease(env, new)
}

+ (id)numberWithUnsignedChar:(u8)value {
    // Foundation stores these as a wider type too: there is no unsigned char
    // case among the CFNumber types.
    msg![env; this numberWithShort:(value as i16)]
}

+ (id)numberWithChar:(i8)value {
    // TODO: for greater efficiency we could return a static-lifetime value

    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithChar:value];
    autorelease(env, new)
}

// TODO: types other than booleans and long longs

// NSCoding implementation
- (id)initWithCoder:(id)coder {
    let class: Class = msg![env; coder class];
    let keyed_unarch_class: Class = msg_class![env; NSKeyedUnarchiver class];
    let nib_archive_class: Class = msg_class![env; _tapHLE_NIBArchiveDecoder class];
    let new_num = if env.objc.class_is_subclass_of(class, keyed_unarch_class) {
        ns_keyed_unarchiver::decode_current_number(env, coder)
    } else if env.objc.class_is_subclass_of(class, nib_archive_class) {
        _nib_archive_decoder::decode_current_number(env, coder)
    } else {
        unimplemented!();
    };
    release(env, this);
    new_num
}
- (())encodeWithCoder:(id)coder {
    let host_object = env.objc.borrow::<NSNumberHostObject>(this);
    let (key, val) = match host_object {
        NSNumberHostObject::Int(i) => ("NS.intval", plist::Value::Integer((*i).into())),
        NSNumberHostObject::Double(d) => ("NS.dblval", plist::Value::Real(*d)),
        NSNumberHostObject::Bool(b) => ("NS.boolval", plist::Value::Boolean(*b)),
        NSNumberHostObject::Float(f) => ("NS.dblval", plist::Value::Real((*f).into())),
        NSNumberHostObject::UnsignedLongLong(i) => ("NS.intval", plist::Value::Integer((*i).into())),
        // All the remaining types fit in a signed 64-bit integer.
        _ => ("NS.intval", plist::Value::Integer(host_object.as_long_long().into())),
    };

    let scope = get_value_to_encode_for_current_key(env, coder);
    scope.insert(key.to_string(), val);
}

- (id)initWithBool:(bool)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Bool(value);
    this
}

- (id)initWithFloat:(f32)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Float(value);
    this
}

- (id)initWithDouble:(f64)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Double(value);
    this
}

- (id)initWithLongLong:(i64)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::LongLong(value);
    this
}

- (id)initWithUnsignedInt:(u32)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::UnsignedInt(value);
    this
}

- (id)initWithInt:(i32)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Int(value);
    this
}

- (id)initWithLong:(i32)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Int(value);
    this
}

- (id)initWithInteger:(NSInteger)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Int(value);
    this
}

- (id)initWithUnsignedInteger:(NSUInteger)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::UnsignedInt(value);
    this
}

- (id)initWithUnsignedLongLong:(u64)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::UnsignedLongLong(value);
    this
}

- (id)initWithShort:(i16)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Short(value);
    this
}

- (id)initWithUnsignedShort:(u16)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::UnsignedShort(value);
    this
}

- (id)initWithChar:(i8)value {
    *env.objc.borrow_mut(this) = NSNumberHostObject::Char(value);
    this
}

- (bool)boolValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_bool()
}

- (NSInteger)integerValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_int()
}

- (i32)intValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_int()
}

- (i32)longValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_int()
}

- (f32)floatValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_float()
}

- (f64)doubleValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_double()
}

- (i64)longLongValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_long_long()
}

- (u64)unsignedLongLongValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_unsigned_long_long()
}

- (u32)unsignedIntValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_unsigned_int()
}

- (NSUInteger)unsignedIntegerValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_unsigned_int()
}

- (i16)shortValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_short()
}

- (u16)unsignedShortValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_unsigned_short()
}

- (i8)charValue {
    env.objc.borrow::<NSNumberHostObject>(this).as_char()
}

- (ConstPtr<u8>)objCType {
    let objc_type = env.objc.borrow::<NSNumberHostObject>(this).objc_type();
    get_objc_type_string(env, objc_type)
}

- (id)description {
    msg![env; this stringValue]
}

- (id)stringValue {
    msg![env; this descriptionWithLocale:nil]
}
- (id)descriptionWithLocale:(id)locale {
    assert_eq!(locale, nil); // TODO
    // TODO: do not alloc format strings each time
    let format = match env.objc.borrow(this) {
        NSNumberHostObject::Bool(_) | NSNumberHostObject::Char(_) | NSNumberHostObject::Int(_) => from_rust_string(env, "%i".to_string()),
        NSNumberHostObject::Double(_) => from_rust_string(env, "%0.16g".to_string()),
        NSNumberHostObject::Float(_) => from_rust_string(env, "%0.7g".to_string()),
        NSNumberHostObject::LongLong(_) => from_rust_string(env, "%lli".to_string()),
        NSNumberHostObject::Short(_) => from_rust_string(env, "%hi".to_string()),
        NSNumberHostObject::UnsignedInt(_) => from_rust_string(env, "%u".to_string()),
        NSNumberHostObject::UnsignedLongLong(_) => from_rust_string(env, "%llu".to_string()),
        NSNumberHostObject::UnsignedShort(_) => from_rust_string(env, "%hu".to_string()),
    };
    let ns_string_class = env.objc.get_known_class("NSString", &mut env.mem);
    let sel = env.objc.lookup_selector("stringWithFormat:").unwrap();
    // TODO: type info for host-to-host message calls with var-args
    let res = match env.objc.borrow(this) {
        NSNumberHostObject::Bool(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value as i32)),
        NSNumberHostObject::Char(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::Double(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::Float(value) => {
            // Need to promote float to double for the expected argument of %g
            crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value as f64))
        },
        NSNumberHostObject::Int(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::LongLong(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::Short(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::UnsignedInt(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::UnsignedLongLong(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
        NSNumberHostObject::UnsignedShort(value) => crate::objc::msg_send_no_type_checking(env, (ns_string_class, sel, format, *value)),
    };
    release(env, format);
    res
}

- (NSUInteger)hash {
    // The only requirement for [obj hash] is that values that compare equal
    // (via [obj isEqual] have the same hash. Hashing the underlying
    // bits works here.
    let value =
    match env.objc.borrow(this) {
        NSNumberHostObject::Bool(value) => *value as u64,
        NSNumberHostObject::UnsignedLongLong(value) => *value,
        NSNumberHostObject::UnsignedInt(value) => *value as u64,
        NSNumberHostObject::Int(value) => *value as u64,
        NSNumberHostObject::LongLong(value) => *value as u64,
        NSNumberHostObject::Float(value) => value.to_bits() as u64,
        NSNumberHostObject::Double(value) => value.to_bits(),
        NSNumberHostObject::Short(value) => *value as u64,
        NSNumberHostObject::UnsignedShort(value) => *value as u64,
        NSNumberHostObject::Char(value) => *value as u64,
    };
    super::hash_helper(&value)
}

- (bool)isEqual:(id)other {
    if this == other {
        return true;
    }
    let class: Class = msg_class![env; NSNumber class];
    if !msg![env; other isKindOfClass:class] {
        return false;
    }
    msg![env; this isEqualToNumber:other]
}

- (bool)isEqualToNumber:(id)other {
    let res: NSComparisonResult = msg![env; this compare:other];
    res == NSOrderedSame
}

- (NSComparisonResult)compare:(id)other { // NSNumber *
    let num = env.objc.borrow::<NSNumberHostObject>(this);
    let other_num = env.objc.borrow::<NSNumberHostObject>(other);
    let ordering = match (num.is_float(), other_num.is_float()) {
        (false, false) => num.as_i128().cmp(&other_num.as_i128()),
        // In case of having a float, we promote to double for comparison
        _ => {
            // TODO: handle partial cmp fails
            let res = num.as_double().partial_cmp(&other_num.as_double()).unwrap();
            if res == Ordering::Equal {
                // On ties, we compare as i128 as well
                num.as_i128().cmp(&other_num.as_i128())
            } else {
                res
            }
        },
    };
    from_rust_ordering(ordering)
}

// TODO: accessors etc

@end

@implementation NSDecimalNumber: NSNumber

// Backed by a `double`, not by a decimal.
//
// The whole point of NSDecimalNumber is that 0.1 + 0.2 is exactly 0.3, which a
// binary float cannot give. This does not implement that, and an app doing
// currency arithmetic across many operations will accumulate the error
// NSDecimalNumber exists to prevent.
//
// What it does give is the rest of the class's behaviour — parsing, comparison,
// and every NSNumber accessor — over the eighteen or so significant digits a
// double carries, which covers reading a number out of a string and comparing
// it. That is what apps of this era actually use it for, and it beats aborting
// on the class being unimplemented.
//
// Implementing real decimal arithmetic means implementing NSDecimal, its
// 38-digit mantissa and the whole NSDecimalNumberBehaviors rounding protocol.
// Worth doing if an app is ever found that needs it; nothing has yet.

+ (id)decimalNumberWithString:(id)string { // NSString*
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithString:string];
    autorelease(env, new)
}

+ (id)zero {
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithDouble:0.0];
    autorelease(env, new)
}

+ (id)one {
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithDouble:1.0];
    autorelease(env, new)
}

+ (id)notANumber {
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithDouble:(f64::NAN)];
    autorelease(env, new)
}

// A string this cannot parse gives NaN, which is what Apple's does — it does
// not return nil and does not raise.
- (id)initWithString:(id)string { // NSString*
    let value = if string == nil {
        f64::NAN
    } else {
        let text = super::ns_string::to_rust_string(env, string);
        text.trim().parse::<f64>().unwrap_or(f64::NAN)
    };
    msg![env; this initWithDouble:value]
}

- (id)decimalNumberByAdding:(id)other { // NSDecimalNumber*
    let a: f64 = msg![env; this doubleValue];
    let b: f64 = msg![env; other doubleValue];
    let class: Class = msg![env; this class];
    let new: id = msg![env; class alloc];
    let new: id = msg![env; new initWithDouble:(a + b)];
    autorelease(env, new)
}

- (id)decimalNumberBySubtracting:(id)other { // NSDecimalNumber*
    let a: f64 = msg![env; this doubleValue];
    let b: f64 = msg![env; other doubleValue];
    let class: Class = msg![env; this class];
    let new: id = msg![env; class alloc];
    let new: id = msg![env; new initWithDouble:(a - b)];
    autorelease(env, new)
}

- (id)decimalNumberByMultiplyingBy:(id)other { // NSDecimalNumber*
    let a: f64 = msg![env; this doubleValue];
    let b: f64 = msg![env; other doubleValue];
    let class: Class = msg![env; this class];
    let new: id = msg![env; class alloc];
    let new: id = msg![env; new initWithDouble:(a * b)];
    autorelease(env, new)
}

- (id)decimalNumberByDividingBy:(id)other { // NSDecimalNumber*
    let a: f64 = msg![env; this doubleValue];
    let b: f64 = msg![env; other doubleValue];
    let class: Class = msg![env; this class];
    let new: id = msg![env; class alloc];
    let new: id = msg![env; new initWithDouble:(a / b)];
    autorelease(env, new)
}

@end

};

/// Whether an `NSNumber` is holding a boolean rather than a number.
///
/// Apple's answer to this question is that they are different classes:
/// `+[NSNumber numberWithBool:]` returns a `__NSCFBoolean`, which is a
/// `CFBoolean`, while every other constructor returns a `CFNumber`. tapHLE has
/// one class and a host-object variant, so the distinction lives here, where
/// Core Foundation can ask for it without reaching into a Foundation type.
pub fn is_boolean(env: &mut Environment, this: id) -> bool {
    matches!(
        env.objc.borrow::<NSNumberHostObject>(this),
        NSNumberHostObject::Bool(_)
    )
}

pub fn is_conversion_lossless(env: &mut Environment, this: id, type_: CFNumberType) -> bool {
    let num = env.objc.borrow::<NSNumberHostObject>(this);
    let num2: id = match type_ {
        kCFNumberSInt32Type | kCFNumberIntType => {
            let val: i32 = num.as_int();
            msg_class![env; NSNumber numberWithInt:val]
        }
        kCFNumberFloat32Type | kCFNumberFloatType => {
            let val: f32 = num.as_float();
            msg_class![env; NSNumber numberWithFloat:val]
        }
        kCFNumberSInt16Type | kCFNumberShortType => {
            let val: i16 = num.as_short();
            msg_class![env; NSNumber numberWithShort:val]
        }
        kCFNumberSInt8Type | kCFNumberCharType => {
            let val: i8 = num.as_char();
            msg_class![env; NSNumber numberWithChar:val]
        }
        kCFNumberSInt64Type | kCFNumberLongLongType => {
            let val: i64 = num.as_long_long();
            msg_class![env; NSNumber numberWithLongLong:val]
        }
        kCFNumberFloat64Type | kCFNumberDoubleType => {
            let val: f64 = num.as_double();
            msg_class![env; NSNumber numberWithDouble:val]
        }
        _ => unimplemented!("is_conversion_lossless for {}", type_),
    };
    msg![env; this isEqualToNumber:num2]
}

#[cfg(test)]
mod tests {
    use super::NSNumberHostObject;

    #[test]
    fn number_variants_have_32_bit_objc_type_encodings() {
        assert_eq!(NSNumberHostObject::Bool(false).objc_type(), "c");
        assert_eq!(NSNumberHostObject::Char(0).objc_type(), "c");
        assert_eq!(NSNumberHostObject::UnsignedLongLong(0).objc_type(), "Q");
        assert_eq!(NSNumberHostObject::UnsignedInt(0).objc_type(), "I");
        assert_eq!(NSNumberHostObject::Int(0).objc_type(), "i");
        assert_eq!(NSNumberHostObject::LongLong(0).objc_type(), "q");
        assert_eq!(NSNumberHostObject::Float(0.0).objc_type(), "f");
        assert_eq!(NSNumberHostObject::Double(0.0).objc_type(), "d");
        assert_eq!(NSNumberHostObject::Short(0).objc_type(), "s");
        assert_eq!(NSNumberHostObject::UnsignedShort(0).objc_type(), "S");
    }
}
