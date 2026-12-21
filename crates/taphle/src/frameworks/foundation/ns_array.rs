/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! The `NSArray` class cluster, including `NSMutableArray`.

use super::ns_enumerator::{fast_enumeration_helper, NSFastEnumerationState};
use super::ns_property_list_serialization::{
    deserialize_plist_from_file, deserialize_plist_from_file_with_options,
    NSPropertyListBinaryFormat_v1_0, NSPropertyListMutableContainers,
};
use super::ns_sort_descriptor;
use super::{
    _nib_archive_decoder, ns_keyed_unarchiver, ns_string, ns_url, NSComparisonResult, NSNotFound,
    NSRange, NSUInteger,
};
use crate::abi::{CallFromHost, DotDotDot, GuestFunction};
use crate::frameworks::foundation::ns_keyed_archiver::{
    encode_object, get_value_to_encode_for_current_key,
};
use crate::fs::GuestPath;
use crate::libc::stdlib::qsort::qsort_generic;
use crate::mem::{ConstPtr, MutPtr, MutVoidPtr, Ptr};
use crate::objc::{
    autorelease, id, msg, msg_class, msg_send, nil, objc_classes, release, retain, Class,
    ClassExports, HostObject, NSZonePtr, TrivialHostObject, SEL,
};
use crate::Environment;

struct ObjectEnumeratorHostObject {
    /// the enumerated collection, NSArray *
    array: id,
    /// an iterator
    iterator: std::vec::IntoIter<id>,
}
impl HostObject for ObjectEnumeratorHostObject {}

/// Belongs to _tapHLE_NSArray
#[derive(Debug, Default)]
pub(super) struct ArrayHostObject {
    pub(super) array: Vec<id>,
}
impl HostObject for ArrayHostObject {}

/// Whether a guest subclass of `NSArray` or `NSMutableArray` follows the
/// documented rules for subclassing a class cluster: it keeps its contents in
/// storage of its own and overrides the primitive methods that everything else
/// is built on. Such a class works as itself, and needs nothing from
/// `_tapHLE_NSArray`. `CHCircularBuffer` from CHDataStructures is an example.
fn has_own_storage(env: &mut Environment, class: Class, base: &'static str) -> bool {
    let base = env.objc.get_known_class(base, &mut env.mem);
    ["count", "objectAtIndex:"].iter().all(|name| {
        env.objc.lookup_selector(name).is_some_and(|sel| {
            env.objc
                .class_overrides_method_of_superclass(class, sel, base)
        })
    })
}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

// NSArray is an abstract class. A subclass must provide:
// - (NSUInteger)count;
// - (id)objectAtIndex:(NSUInteger)index;
// We can pick whichever subclass we want for the various alloc methods.
// For the time being, that will always be _tapHLE_NSArray.
@implementation NSArray: NSObject

+ (id)allocWithZone:(NSZonePtr)zone {
    // A guest subclass of NSArray gets a working _tapHLE_NSArray rather than an
    // instance of itself. That loses the subclass identity, so a check for the
    // app's own class fails while -isKindOfClass:[NSArray class] still passes,
    // and any method the subclass added is not found.
    //
    // It is the wrong answer, and it is a much better one than aborting.
    // tapHLE's array primitives live on the concrete class, not on NSArray, so
    // an instance of the subclass would have no storage and would fail on
    // -count; there is no version of honouring the subclass that works without
    // making NSArray itself concrete.
    //
    // In practice these subclasses are helpers — an app may ship an
    // AS_NSArrayJSONSerializable — where the class exists to hang methods off
    // and the instances are ordinary arrays.
    if this != env.objc.get_known_class("NSArray", &mut env.mem) {
        if has_own_storage(env, this, "NSArray") {
            return env.objc.alloc_object(this, Box::new(TrivialHostObject), &mut env.mem);
        }
        log_once!("TODO: a guest subclass of NSArray was allocated; it gets a plain array and loses its own class");
    }
    msg_class![env; _tapHLE_NSArray allocWithZone:zone]
}

+ (id)array {
    let array: id = msg![env; this new];
    autorelease(env, array)
}

+ (id)arrayWithArray:(id)other { // NSArray*
    let array: id = msg![env; this alloc];
    let array: id = msg![env; array initWithArray:other];
    autorelease(env, array)
}

// These probably comes from some category related to plists.
+ (id)arrayWithContentsOfFile:(id)path { // NSString*
    let array: id = msg![env; this alloc];
    let array: id = msg![env; array initWithContentsOfFile:path];
    autorelease(env, array)
}
+ (id)arrayWithContentsOfURL:(id)url { // NSURL*
    let array: id = msg![env; this alloc];
    let array: id = msg![env; array initWithContentsOfURL:url];
    autorelease(env, array)
}

+ (id)arrayWithObject:(id)object {
    retain(env, object);
    let objects = vec![object];
    let array = from_vec(env, objects);
    autorelease(env, array)
}
+ (id)arrayWithObjects:(id)first_obj, ...args {
    let objects = if first_obj == nil {
        vec![]
    } else {
        retain(env, first_obj);
        let mut objects = vec![first_obj];
        let mut varargs = args.start();
        loop {
            let next_arg: id = varargs.next(env);
            if next_arg.is_null() {
                break;
            }
            retain(env, next_arg);
            objects.push(next_arg);
        }
        objects
    };
    let array = from_vec(env, objects);
    autorelease(env, array)
}
+ (id)arrayWithObjects:(ConstPtr<id>)objects_ptr count:(NSUInteger)count {
    let array: id = msg![env; this alloc];
    let array: id = msg![env; array initWithObjects:objects_ptr count:count];
    autorelease(env, array)
}

// These probably comes from some category related to plists.
- (id)initWithContentsOfFile:(id)path { // NSString*
    release(env, this);
    if path == nil {
        // There is no file to read, so there is no array. Apps reach here by
        // building a path out of something that turned out to be nil, and
        // expect the same nil they would get for a file that does not exist.
        return nil;
    }
    let path = ns_string::to_rust_string(env, path);
    deserialize_plist_from_file(
        env,
        GuestPath::new(&path),
        /* array_expected: */ true,
    )
}
- (id)initWithContentsOfURL:(id)url { // NSURL*
    release(env, this);
    let path = ns_url::to_rust_path(env, url);
    deserialize_plist_from_file(env, &path, /* array_expected: */ true)
}

- (bool)writeToFile:(id)path // NSString*
         atomically:(bool)atomically {
    let error_desc: MutPtr<id> = Ptr::null();
    let data: id = msg_class![env; NSPropertyListSerialization
            dataFromPropertyList:this
                          format:NSPropertyListBinaryFormat_v1_0
                errorDescription:error_desc];
    let res = msg![env; data writeToFile:path atomically:atomically];
    log_dbg!(
        "[(NSArray *){:?} writeToFile:{:?} atomically:{}] -> {}",
        this,
        ns_string::to_rust_string(env, path),
        atomically,
        res
    );
    res
}

// NSCopying implementation
- (id)copyWithZone:(NSZonePtr)_zone {
    retain(env, this)
}

- (NSUInteger)indexOfObject:(id)object {
    let count: NSUInteger = msg![env; this count];
    for i in 0..count {
        let curr_object: id = msg![env; this objectAtIndex:i];
        let equal: bool = msg![env; object isEqual:curr_object];
        if equal {
            return i;
        }
    }
    NSNotFound as NSUInteger
}
// Send one message to every element.
//
// The elements are snapshotted first. UIKit and app code routinely use this to
// tell every subview to remove itself, or to invalidate every timer in a list,
// and those messages mutate the receiver mid-iteration; walking the live array
// would skip elements or index past its end. Apple's documents the array as
// not to be mutated during the call, but tolerating it costs one clone and
// turns a crash into the obvious behaviour.
//
// A nil element is skipped rather than messaged. An array cannot hold nil, so
// this only arises for the non-retaining variants, where an element may have
// died.
- (())makeObjectsPerformSelector:(SEL)selector {
    let count: NSUInteger = msg![env; this count];
    let mut objects = Vec::with_capacity(count as usize);
    for i in 0..count {
        objects.push(msg![env; this objectAtIndex:i]);
    }
    for object in objects {
        if object != nil {
            () = msg_send(env, (object, selector));
        }
    }
}

- (())makeObjectsPerformSelector:(SEL)selector withObject:(id)argument {
    let count: NSUInteger = msg![env; this count];
    let mut objects = Vec::with_capacity(count as usize);
    for i in 0..count {
        objects.push(msg![env; this objectAtIndex:i]);
    }
    for object in objects {
        if object != nil {
            () = msg_send(env, (object, selector, argument));
        }
    }
}

- (bool)containsObject:(id)object {
    let idx: NSUInteger = msg![env; this indexOfObject:object];
    idx != NSNotFound as NSUInteger
}

- (NSUInteger)indexOfObjectIdenticalTo:(id)object {
    let count: NSUInteger = msg![env; this count];
    msg![env; this indexOfObjectIdenticalTo:object inRange:(NSRange { location: 0, length: count })]
}

- (NSUInteger)indexOfObjectIdenticalTo:(id)object inRange:(NSRange)range {
    for i in range.location..(range.location + range.length) {
        let current: id = msg![env; this objectAtIndex:i];
        if current == object {
            return i;
        }
    }
    NSNotFound as NSUInteger
}

- (id)arrayByAddingObject:(id)object {
    let new: id = msg_class![env; NSMutableArray arrayWithArray:this];
    () = msg![env; new addObject:object];
    msg_class![env; NSArray arrayWithArray:new]
}

- (id)arrayByAddingObjectsFromArray:(id)other { // NSArray*
    let new: id = msg_class![env; NSMutableArray arrayWithArray:this];
    if other != nil {
        () = msg![env; new addObjectsFromArray:other];
    }
    msg_class![env; NSArray arrayWithArray:new]
}

- (id)firstObjectCommonWithArray:(id)other { // NSArray*
    let count: NSUInteger = msg![env; this count];
    for i in 0..count {
        let object: id = msg![env; this objectAtIndex:i];
        let common: bool = msg![env; other containsObject:object];
        if common {
            return object;
        }
    }
    nil
}

- (id)objectAtIndexedSubscript:(NSUInteger)index {
    msg![env; this objectAtIndex:index]
}

- (id)firstObject {
    let size: NSUInteger = msg![env; this count];
    if size == 0 {
        return nil;
    }
    msg![env; this objectAtIndex:0u32]
}

- (id)lastObject {
    let size: NSUInteger = msg![env; this count];
    if size == 0 {
        return nil;
    }
    msg![env; this objectAtIndex:(size - 1)]
}

// NSPathUtilities. Returns the receiver's elements whose path extension is one
// of `extensions`. Apple documents the comparison as case-insensitive, and an
// extension in the argument array may be written with or without a leading dot.
- (id)pathsMatchingExtensions:(id)extensions { // NSArray* of NSString*
    let mut wanted: Vec<String> = Vec::new();
    let extension_count: NSUInteger = msg![env; extensions count];
    for i in 0..extension_count {
        let extension: id = msg![env; extensions objectAtIndex:i];
        let extension = ns_string::to_rust_string(env, extension);
        let extension = extension.trim_start_matches('.').to_lowercase();
        wanted.push(extension);
    }

    let result: id = msg_class![env; NSMutableArray array];
    let count: NSUInteger = msg![env; this count];
    for i in 0..count {
        let path: id = msg![env; this objectAtIndex:i];
        let path_extension: id = msg![env; path pathExtension];
        let path_extension = ns_string::to_rust_string(env, path_extension).to_lowercase();
        if wanted.contains(&path_extension) {
            () = msg![env; result addObject:path];
        }
    }
    // Documented to return an NSArray.
    let immutable: id = msg![env; result copy];
    autorelease(env, immutable)
}

- (id)componentsJoinedByString:(id)str { // NSString *
    let res: id = msg_class![env; NSMutableString new];
    let count: NSUInteger = msg![env; this count];
    if count == 0 {
        autorelease(env, res);
        return res;
    }
    for i in 0..count {
        let curr_object: id = msg![env; this objectAtIndex:i];
        let curr_desc: id = msg![env; curr_object description];
        () = msg![env; res appendString:curr_desc];
        if i != count-1 {
            () = msg![env; res appendString:str];
        }
    }
    let res_imm = msg![env; res copy];
    release(env, res);
    autorelease(env, res_imm)
}

- (id)sortedArrayUsingFunction:(GuestFunction)comparator
                       context:(MutVoidPtr)context {
    let array = msg![env; this mutableCopy];
    () = msg![env; array sortUsingFunction:comparator context:context];
    let array_imm = msg![env; array copy];
    release(env, array);
    autorelease(env, array_imm)
}

- (NSUInteger)hash {
    // TODO: define better hash
    msg![env; this count]
}
- (bool)isEqual:(id)other {
    if this == other {
        return true;
    }
    let class: Class = msg_class![env; NSArray class];
    if !msg![env; other isKindOfClass:class] {
        return false;
    }
    msg![env; this isEqualToArray:other]
}
- (bool)isEqualToArray:(id)other { // NSArray *
    if other == nil {
        return false;
    }
    let count: NSUInteger = msg![env; this count];
    let other_count: NSUInteger = msg![env; other count];
    if count != other_count {
        return false;
    }
    for i in 0..count {
        let curr_object: id = msg![env; this objectAtIndex:i];
        let curr_other_object: id = msg![env; other objectAtIndex:i];
        let equal: bool = msg![env; curr_object isEqual:curr_other_object];
        if !equal {
            return false;
        }
    }
    true
}

@end

// NSMutableArray is an abstract class. A subclass must provide everything
// NSArray provides, plus:
// - (void)insertObject:(id)object atIndex:(NSUInteger)index;
// - (void)removeObjectAtIndex:(NSUInteger)index;
// - (void)addObject:(id)object;
// - (void)removeLastObject
// - (void)replaceObjectAtIndex:(NSUInteger)index withObject:(id)object;
// Note that it inherits from NSArray, so we must ensure we override any default
// methods that would be inappropriate for mutability.
@implementation NSMutableArray: NSArray

+ (id)allocWithZone:(NSZonePtr)zone {
    // See the note on +[NSArray allocWithZone:]: the same trade, for the same
    // reason.
    if this != env.objc.get_known_class("NSMutableArray", &mut env.mem) {
        if has_own_storage(env, this, "NSMutableArray") {
            return env.objc.alloc_object(this, Box::new(TrivialHostObject), &mut env.mem);
        }
        log_once!("TODO: a guest subclass of NSMutableArray was allocated; it gets a plain array and loses its own class");
    }
    msg_class![env; _tapHLE_NSMutableArray allocWithZone:zone]
}

+ (id)arrayWithCapacity:(NSUInteger)capacity {
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithCapacity:capacity];
    autorelease(env, new)
}

+ (id)arrayWithArray:(id)array {
    let new: id = msg![env; this alloc];
    () = msg![env; new addObjectsFromArray:array];
    autorelease(env, new)
}

+ (id)arrayWithObjects:(id)firstObj, ...args {
    retain(env, firstObj);
    let mut objects = vec![firstObj];
    let mut varargs = args.start();
    loop {
        let next_arg: id = varargs.next(env);
        if next_arg.is_null() {
            break;
        }
        retain(env, next_arg);
        objects.push(next_arg);
    }
    let array = mutable_from_vec(env, objects);
    autorelease(env, array)
}

// These probably comes from some category related to plists.
- (id)initWithContentsOfFile:(id)path { // NSString*
    release(env, this);
    if path == nil {
        return nil;
    }
    let path = ns_string::to_rust_string(env, path);
    let tmp = deserialize_plist_from_file_with_options(
        env,
        GuestPath::new(&path),
        /* array_expected: */ true,
        NSPropertyListMutableContainers,
    );
    if tmp == nil {
        return nil;
    }
    // We should respect mutability of the top most container!
    let res = msg_class![env; NSMutableArray alloc];
    let res = msg![env; res initWithArray:tmp];
    release(env, tmp);
    res
}
- (id)initWithContentsOfURL:(id)url { // NSURL*
    release(env, this);
    let path = ns_url::to_rust_path(env, url);
    let tmp = deserialize_plist_from_file_with_options(env, &path, /* array_expected: */ true, NSPropertyListMutableContainers);
    if tmp == nil {
        return nil;
    }
    // We should respect mutability of the top most container!
    let res = msg_class![env; NSMutableArray alloc];
    let res = msg![env; res initWithArray:tmp];
    release(env, tmp);
    res
}

- (())exchangeObjectAtIndex:(NSUInteger)first withObjectAtIndex:(NSUInteger)second {
    let first_object: id = msg![env; this objectAtIndex:first];
    let second_object: id = msg![env; this objectAtIndex:second];
    retain(env, first_object);
    () = msg![env; this replaceObjectAtIndex:first withObject:second_object];
    () = msg![env; this replaceObjectAtIndex:second withObject:first_object];
    release(env, first_object);
}

- (())removeObjectIdenticalTo:(id)object {
    let count: NSUInteger = msg![env; this count];
    // Keep it alive: the array may hold the last reference.
    retain(env, object);
    for i in (0..count).rev() {
        let current: id = msg![env; this objectAtIndex:i];
        if current == object {
            () = msg![env; this removeObjectAtIndex:i];
        }
    }
    release(env, object);
}

- (())removeObjectsAtIndexes:(id)indexes { // NSIndexSet*
    let mut index: NSUInteger = msg![env; indexes lastIndex];
    while index != NSNotFound as NSUInteger {
        () = msg![env; this removeObjectAtIndex:index];
        index = msg![env; indexes indexLessThanIndex:index];
    }
}

- (())addObjectsFromArray:(id)other { // NSArray*
    let enumerator: id = msg![env; other objectEnumerator];
    loop {
        let next: id = msg![env; enumerator nextObject];
        if next == nil {
            break;
        }
        () = msg![env; this addObject:next];
    }
}

// NSCopying implementation
- (id)copyWithZone:(NSZonePtr)_zone {
    let other: id = msg_class![env; NSArray alloc];
    let other: id = msg![env; other initWithArray:this];
    other
}

@end

// Our private subclass that is the single implementation of NSArray for the
// time being.
@implementation _tapHLE_NSArray: NSArray

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(ArrayHostObject {
        array: Vec::new(),
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (id)init {
    // Adopt an instance a guest subclass allocated itself instead of through
    // +alloc; see ObjC::ensure_host_object. For an object tapHLE did allocate
    // this is a no-op, because +allocWithZone: already installed the storage.
    env.objc.ensure_host_object::<ArrayHostObject>(this);
    this
}

// NSCoding implementation
- (id)initWithCoder:(id)coder {
    init_with_coder_inner(env, this, coder)
}
- (())encodeWithCoder:(id)coder {
    encode_with_coder_inner(env, this, coder)
}

- (id)initWithArray:(id)array { // NSArray*
    let mut objects = Vec::new();
    let enumerator: id = msg![env; array objectEnumerator];
    loop {
        let next: id = msg![env; enumerator nextObject];
        if next == nil {
            break;
        }
        objects.push(next);
        retain(env, next);
    }
    env.objc.borrow_mut::<ArrayHostObject>(this).array = objects;
    this
}

- (id)initWithObjects:(id)firstObj, ...args {
    init_with_objects_varargs_inner(env, this, firstObj, args)
}

- (id)initWithObjects:(ConstPtr<id>)objects_ptr count:(NSUInteger)count {
    init_with_objects_count_inner(env, this, objects_ptr, count)
}

- (())dealloc {
    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(this);
    let array = std::mem::take(&mut host_object.array);

    for object in array {
        release(env, object);
    }

    env.objc.dealloc_object(this, &mut env.mem)
}

// NSMutableCopying implementation
- (id)mutableCopyWithZone:(NSZonePtr)_zone {
    mutable_copy_inner(env, this)
}

- (id)objectEnumerator { // NSEnumerator*
    object_enumerator_inner(env, this)
}
- (id)reverseObjectEnumerator { // NSEnumerator*
    reverse_object_enumerator_inner(env, this)
}

// NSFastEnumeration implementation
- (NSUInteger)countByEnumeratingWithState:(MutPtr<NSFastEnumerationState>)state
                                  objects:(MutPtr<id>)stackbuf
                                    count:(NSUInteger)len {
    let count: NSUInteger = msg![env; this count];
    fast_enumeration_helper(env, this, |env, idx| {
        if idx < count {
            msg![env; this objectAtIndex:idx]
        } else {
            nil
        }
    }, state, stackbuf, len)
}

// TODO: more init methods, etc

- (NSUInteger)count {
    env.objc.borrow::<ArrayHostObject>(this).array.len().try_into().unwrap()
}
- (id)objectAtIndex:(NSUInteger)index {
    // Foundation raises NSRangeException here. tapHLE cannot raise, and the
    // Rust panic that stood in for it reported the app's own bounds bug as an
    // emulator crash. Return nil and say what happened: an app with a @try
    // around this survives on device, and one without at least fails somewhere
    // it chose.
    let array = &env.objc.borrow::<ArrayHostObject>(this).array;
    match array.get(index as usize) {
        Some(&object) => object,
        None => {
            let count = array.len();
            log!(
                "Warning: objectAtIndex:{} on array {:?} is out of bounds for {} elements, which Foundation would raise NSRangeException for; returning nil",
                index, this, count
            );
            nil
        }
    }
}

- (id)description {
    build_description(env, this)
}

- (id)subarrayWithRange:(NSRange)range {
    let mut tmp = Vec::new();
    tmp.extend_from_slice(
        &env.objc.borrow::<ArrayHostObject>(this).array[range.location as usize..(range.location + range.length) as usize]
    );
    for &obj in &tmp {
        retain(env, obj);
    }
    let res = from_vec(env, tmp);
    autorelease(env, res)
}

- (id)sortedArrayUsingSelector:(SEL)comparator {
    let new = msg![env; this mutableCopy];
    () = msg![env; new sortUsingSelector:comparator];
    autorelease(env, new)
}

- (id)sortedArrayUsingDescriptors:(id)descriptors { // NSArray* of NSSortDescriptor*
    let new = msg![env; this mutableCopy];
    () = msg![env; new sortUsingDescriptors:descriptors];
    autorelease(env, new)
}

@end

// Special variant for use by CFArray with NULL callbacks: objects aren't
// necessarily Objective-C objects and won't be retained/released.
@implementation _tapHLE_NSArray_non_retaining: _tapHLE_NSArray

- (())dealloc {
    env.objc.dealloc_object(this, &mut env.mem)
}

@end

@implementation _tapHLE_NSArray_ObjectEnumerator: NSEnumerator

- (id)nextObject {
    let host_obj = env.objc.borrow_mut::<ObjectEnumeratorHostObject>(this);
    host_obj.iterator.next().map_or(nil, |o| o)
}

- (())dealloc {
    let host_obj = env.objc.borrow::<ObjectEnumeratorHostObject>(this);
    release(env, host_obj.array);
    env.objc.dealloc_object(this, &mut env.mem)
}

@end

// Our private subclass that is the single implementation of NSMutableArray for
// the time being.
@implementation _tapHLE_NSMutableArray: NSMutableArray

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(ArrayHostObject {
        array: Vec::new(),
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (id)init {
    // See the immutable class's init: JSONKit's JKArray allocates its own
    // instances and then sends init.
    env.objc.ensure_host_object::<ArrayHostObject>(this);
    this
}

- (id)initWithCapacity:(NSUInteger)capacity {
    env.objc.ensure_host_object::<ArrayHostObject>(this);
    env.objc.borrow_mut::<ArrayHostObject>(this).array.reserve(capacity as usize);
    this
}

- (id)initWithArray:(id)array { // NSArray*
    let mut objects = Vec::new();
    let enumerator: id = msg![env; array objectEnumerator];
    loop {
        let next: id = msg![env; enumerator nextObject];
        if next == nil {
            break;
        }
        objects.push(next);
        retain(env, next);
    }
    env.objc.borrow_mut::<ArrayHostObject>(this).array = objects;
    this
}

// Inherited from NSArray. These are not reached through _tapHLE_NSArray,
// because the mutable class descends from NSMutableArray rather than from the
// immutable implementation, so they have to be provided here as well.
- (id)initWithObjects:(id)firstObj, ...args {
    init_with_objects_varargs_inner(env, this, firstObj, args)
}

- (id)initWithObjects:(ConstPtr<id>)objects_ptr count:(NSUInteger)count {
    init_with_objects_count_inner(env, this, objects_ptr, count)
}

// NSCoding implementation
- (id)initWithCoder:(id)coder {
    init_with_coder_inner(env, this, coder)
}
- (())encodeWithCoder:(id)coder {
    encode_with_coder_inner(env, this, coder)
}

// NSCopying implementation
- (id)copyWithZone:(NSZonePtr)_zone {
    let arr: id = msg_class![env; NSArray alloc];
    let array = env.objc.borrow::<ArrayHostObject>(this).array.clone();
    for &object in &array {
        retain(env, object);
    }
    env.objc.borrow_mut::<ArrayHostObject>(arr).array = array;
    arr
}

// NSMutableCopying implementation
- (id)mutableCopyWithZone:(NSZonePtr)_zone {
    mutable_copy_inner(env, this)
}

- (())dealloc {
    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(this);
    let array = std::mem::take(&mut host_object.array);

    for object in array {
        release(env, object);
    }

    env.objc.dealloc_object(this, &mut env.mem)
}

- (())makeObjectsPerformSelector:(SEL)sel {
    let count: NSUInteger = msg![env; this count];
    for idx in 0..count {
        let obj: id = msg![env; this objectAtIndex:idx];
        let _: id = msg![env; obj performSelector:sel];
    }
}

- (id)objectEnumerator { // NSEnumerator*
    object_enumerator_inner(env, this)
}
- (id)reverseObjectEnumerator { // NSEnumerator*
    reverse_object_enumerator_inner(env, this)
}

- (())sortUsingFunction:(GuestFunction)comparator
                context:(MutVoidPtr)context {
    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(this);
    let mut array = std::mem::take(&mut host_object.array);
    let len = array.len().try_into().unwrap();
    let mut user_data = (env, &mut array);
    qsort_generic(
        &mut user_data,
        len,
        &mut |(env, array), l, r| {
            let (l, r): (usize, usize) = (l.try_into().unwrap(), r.try_into().unwrap());
            comparator.call_from_host(env, (array[l], array[r], context))
        },
        &mut |(_, array), l, r| {
            let (l, r): (usize, usize) = (l.try_into().unwrap(), r.try_into().unwrap());
            array.swap(l, r);
        },
    );
    let (env, _) = user_data;
    env.objc.borrow_mut::<ArrayHostObject>(this).array = array;
}

// Inherited from NSArray, so they must be provided on this concrete class
// too: _tapHLE_NSMutableArray descends from NSMutableArray, not from
// _tapHLE_NSArray, so it inherits none of the immutable class's methods.
- (id)sortedArrayUsingSelector:(SEL)comparator {
    let new = msg![env; this mutableCopy];
    () = msg![env; new sortUsingSelector:comparator];
    autorelease(env, new)
}

- (id)sortedArrayUsingDescriptors:(id)descriptors { // NSArray* of NSSortDescriptor*
    let new = msg![env; this mutableCopy];
    () = msg![env; new sortUsingDescriptors:descriptors];
    autorelease(env, new)
}

// Sorting by NSSortDescriptors, which order by a key path and can be chained:
// the first descriptor that distinguishes two elements decides.
- (())sortUsingDescriptors:(id)descriptors { // NSArray* of NSSortDescriptor*
    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(this);
    let mut array = std::mem::take(&mut host_object.array);
    let len = array.len().try_into().unwrap();
    let mut user_data = (env, &mut array);
    qsort_generic(
        &mut user_data,
        len,
        &mut |(env, array), l, r| {
            let (l, r): (usize, usize) = (l.try_into().unwrap(), r.try_into().unwrap());
            ns_sort_descriptor::compare_with_descriptors(env, descriptors, array[l], array[r])
        },
        &mut |(_, array), l, r| {
            let (l, r): (usize, usize) = (l.try_into().unwrap(), r.try_into().unwrap());
            array.swap(l, r);
        },
    );

    let (env, _) = user_data;
    env.objc.borrow_mut::<ArrayHostObject>(this).array = array;
}

- (())sortUsingSelector:(SEL)comparator {
    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(this);
    let mut array = std::mem::take(&mut host_object.array);
    let len = array.len().try_into().unwrap();
    let mut user_data = (env, &mut array);
    qsort_generic(
        &mut user_data,
        len,
        &mut |(env, array), l, r| {
            let (l, r): (usize, usize) = (l.try_into().unwrap(), r.try_into().unwrap());
            let res: NSComparisonResult = msg_send(env, (array[l], comparator, array[r]));
            res
        },
        &mut |(_, array), l, r| {
            let (l, r): (usize, usize) = (l.try_into().unwrap(), r.try_into().unwrap());
            array.swap(l, r);
        },
    );

    let (env, _) = user_data;
    env.objc.borrow_mut::<ArrayHostObject>(this).array = array;
}

// NSFastEnumeration implementation
- (NSUInteger)countByEnumeratingWithState:(MutPtr<NSFastEnumerationState>)state
                                  objects:(MutPtr<id>)stackbuf
                                    count:(NSUInteger)len {
    // TODO: check that array wasn't mutated!
    let count: NSUInteger = msg![env; this count];
    fast_enumeration_helper(env, this, |env, idx| {
        if idx < count {
            msg![env; this objectAtIndex:idx]
        } else {
            nil
        }
    }, state, stackbuf, len)
}

- (NSUInteger)count {
    env.objc.borrow::<ArrayHostObject>(this).array.len().try_into().unwrap()
}
- (id)objectAtIndex:(NSUInteger)index {
    // Foundation raises NSRangeException here. tapHLE cannot raise, and the
    // Rust panic that stood in for it reported the app's own bounds bug as an
    // emulator crash. Return nil and say what happened: an app with a @try
    // around this survives on device, and one without at least fails somewhere
    // it chose.
    let array = &env.objc.borrow::<ArrayHostObject>(this).array;
    match array.get(index as usize) {
        Some(&object) => object,
        None => {
            let count = array.len();
            log!(
                "Warning: objectAtIndex:{} on array {:?} is out of bounds for {} elements, which Foundation would raise NSRangeException for; returning nil",
                index, this, count
            );
            nil
        }
    }
}

- (id)description {
    build_description(env, this)
}

// TODO: more mutation methods

- (())insertObject:(id)object
           atIndex:(NSUInteger)index {
    retain(env, object);
    env.objc.borrow_mut::<ArrayHostObject>(this).array.insert(index as usize, object);
}

- (())addObject:(id)object {
    retain(env, object);
    env.objc.borrow_mut::<ArrayHostObject>(this).array.push(object);
}

- (())addObjectsFromArray:(id)other { // NSArray*
    let enumerator: id = msg![env; other objectEnumerator];
    loop {
        let next: id = msg![env; enumerator nextObject];
        if next == nil {
            break;
        }
        () = msg![env; this addObject:next];
    }
}

// Documented as equivalent to removing everything and then adding the other
// array's objects, which is exactly how it is implemented here. `other` may be
// this same array, so its contents are read before anything is removed.
- (())setArray:(id)other { // NSArray*
    let mut objects = Vec::new();
    let enumerator: id = msg![env; other objectEnumerator];
    loop {
        let next: id = msg![env; enumerator nextObject];
        if next == nil {
            break;
        }
        retain(env, next);
        objects.push(next);
    }
    let old = std::mem::replace(
        &mut env.objc.borrow_mut::<ArrayHostObject>(this).array,
        objects,
    );
    for object in old {
        release(env, object);
    }
}

- (())removeObject:(id)object {
    let mut to_remove = Vec::new();
    let count: NSUInteger = msg![env; this count];
    for i in 0..count {
        let curr_object: id = msg![env; this objectAtIndex:i];
        let equal: bool = msg![env; object isEqual:curr_object];
        if equal {
            to_remove.push(i);
        }
    }
    // Remove from the back: every removal shifts the following elements down,
    // so ascending order would make each index after the first refer to the
    // wrong element (and could run past the end). This matters whenever an
    // object appears more than once, which `removeObject:` must fully remove.
    // TODO: runtime here is O(n^2), it could be O(n) instead
    for i in to_remove.into_iter().rev() {
        () = msg![env; this removeObjectAtIndex:i];
    }
}

- (())removeObjectsInArray:(id)other { // NSArray*
    // Keep the source objects alive while mutating `this`: the two arrays may
    // be the same object, and removing its last reference would otherwise
    // deallocate an object still needed for later equality checks.
    let source_count: NSUInteger = msg![env; other count];
    let mut source_objects = Vec::with_capacity(source_count as usize);
    for index in 0..source_count {
        let object: id = msg![env; other objectAtIndex:index];
        retain(env, object);
        source_objects.push(object);
    }

    let mut to_remove = Vec::new();
    let count: NSUInteger = msg![env; this count];
    for index in 0..count {
        let object: id = msg![env; this objectAtIndex:index];
        if source_objects
            .iter()
            .any(|&source_object| msg![env; object isEqual:source_object])
        {
            to_remove.push(index);
        }
    }
    for index in to_remove.into_iter().rev() {
        () = msg![env; this removeObjectAtIndex:index];
    }
    for object in source_objects {
        release(env, object);
    }
}

- (())removeObjectAtIndex:(NSUInteger)index {
    let object = env.objc.borrow_mut::<ArrayHostObject>(this).array.remove(index as usize);
    release(env, object)
}

- (())replaceObjectAtIndex:(NSUInteger)index withObject:(id)obj {
    retain(env, obj);
    let object = std::mem::replace(&mut env.objc.borrow_mut::<ArrayHostObject>(this).array[index as usize], obj);
    release(env, object);
}

- (())removeLastObject {
    let object = env.objc.borrow_mut::<ArrayHostObject>(this).array.pop().unwrap();
    release(env, object)
}

- (())removeAllObjects {
    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(this);
    let array = std::mem::take(&mut host_object.array);
    for object in array {
        release(env, object);
    }

    env.objc.borrow_mut::<ArrayHostObject>(this).array = Vec::new()
}

@end

// Special variant for use by CFArray with NULL callbacks: objects aren't
// necessarily Objective-C objects and won't be retained/released.
@implementation _tapHLE_NSMutableArray_non_retaining: _tapHLE_NSMutableArray

- (())dealloc {
    env.objc.dealloc_object(this, &mut env.mem)
}

- (())addObject:(id)object {
    env.objc.borrow_mut::<ArrayHostObject>(this).array.push(object);
}

- (())removeObjectAtIndex:(NSUInteger)index {
    env.objc.borrow_mut::<ArrayHostObject>(this).array.remove(index as usize);
}

- (())removeLastObject {
    env.objc.borrow_mut::<ArrayHostObject>(this).array.pop().unwrap();
}

@end

};

/// Shortcut for host code, roughly equivalent to
/// `[[NSArray alloc] initWithObjects:count]` but without copying.
/// The elements should already be "retained by" the `Vec`.
pub fn from_vec(env: &mut Environment, objects: Vec<id>) -> id {
    let array: id = msg_class![env; NSArray alloc];
    env.objc.borrow_mut::<ArrayHostObject>(array).array = objects;
    array
}

/// Shortcut for host code, roughly equivalent to
/// `[[NSMutableArray alloc] initWithObjects:count]` but without copying.
/// The elements should already be "retained by" the `Vec`.
pub fn mutable_from_vec(env: &mut Environment, objects: Vec<id>) -> id {
    let array: id = msg_class![env; NSMutableArray alloc];
    env.objc.borrow_mut::<ArrayHostObject>(array).array = objects;
    array
}

/// A helper to build a description NSString
/// for a NSArray or a NSMutableArray.
fn build_description(env: &mut Environment, arr: id) -> id {
    // According to docs, this description should be formatted as property list.
    // But by the same docs, it's meant to be used for debugging purposes only.
    let desc: id = msg_class![env; NSMutableString new];
    let prefix: id = ns_string::from_rust_string(env, "(\n".to_string());
    () = msg![env; desc appendString:prefix];
    release(env, prefix);
    let values: Vec<id> = env.objc.borrow_mut::<ArrayHostObject>(arr).array.clone();
    for value in values {
        let value_desc: id = msg![env; value description];
        // TODO: respect nesting and padding
        let format = format!("\t{},\n", ns_string::to_rust_string(env, value_desc));
        let format = ns_string::from_rust_string(env, format);
        () = msg![env; desc appendString:format];
        release(env, format);
    }
    let suffix: id = ns_string::from_rust_string(env, ")".to_string());
    () = msg![env; desc appendString:suffix];
    release(env, suffix);
    let desc_imm = msg![env; desc copy];
    release(env, desc);
    autorelease(env, desc_imm)
}

/// A shared objectEnumerator helper method.
fn object_enumerator_inner(env: &mut Environment, arr: id) -> id {
    let array_host_object: &mut ArrayHostObject = env.objc.borrow_mut(arr);
    let vec = array_host_object.array.to_vec();
    object_enumerator_inner_helper(env, arr, vec)
}

/// A shared reverseObjectEnumerator helper method.
fn reverse_object_enumerator_inner(env: &mut Environment, arr: id) -> id {
    let array_host_object: &mut ArrayHostObject = env.objc.borrow_mut(arr);
    // TODO: avoid copying?
    let vec = array_host_object
        .array
        .iter()
        .rev()
        .cloned()
        .collect::<Vec<_>>();
    object_enumerator_inner_helper(env, arr, vec)
}

fn object_enumerator_inner_helper(env: &mut Environment, arr: id, vec: Vec<id>) -> id {
    let host_object = Box::new(ObjectEnumeratorHostObject {
        array: arr,
        iterator: vec.into_iter(),
    });
    retain(env, arr);
    let class = env
        .objc
        .get_known_class("_tapHLE_NSArray_ObjectEnumerator", &mut env.mem);
    let enumerator = env.objc.alloc_object(class, host_object, &mut env.mem);
    autorelease(env, enumerator)
}

/// Shared body of `-[NSArray initWithObjects:]`, the nil-terminated variadic
/// initializer. `NSMutableArray` inherits it from `NSArray`, so both concrete
/// classes need it.
fn init_with_objects_varargs_inner(
    env: &mut Environment,
    arr: id,
    first_obj: id,
    args: DotDotDot,
) -> id {
    retain(env, first_obj);
    let mut objects = vec![first_obj];
    let mut varargs = args.start();
    loop {
        let next_arg: id = varargs.next(env);
        if next_arg.is_null() {
            break;
        }
        retain(env, next_arg);
        objects.push(next_arg);
    }
    env.objc.borrow_mut::<ArrayHostObject>(arr).array = objects;
    arr
}

/// Shared body of `-[NSArray initWithObjects:count:]`, the C-array
/// initializer. As above, `NSMutableArray` inherits it too.
fn init_with_objects_count_inner(
    env: &mut Environment,
    arr: id,
    objects_ptr: ConstPtr<id>,
    count: NSUInteger,
) -> id {
    let mut objects = Vec::with_capacity(count as usize);
    for i in 0..count {
        let obj: id = env.mem.read(objects_ptr + i);
        retain(env, obj);
        objects.push(obj);
    }
    env.objc.borrow_mut::<ArrayHostObject>(arr).array = objects;
    arr
}

fn mutable_copy_inner(env: &mut Environment, arr: id) -> id {
    let mut_arr: id = msg_class![env; NSMutableArray alloc];
    let array = env.objc.borrow::<ArrayHostObject>(arr).array.clone();
    for &object in &array {
        retain(env, object);
    }
    env.objc.borrow_mut::<ArrayHostObject>(mut_arr).array = array;
    mut_arr
}

fn init_with_coder_inner(env: &mut Environment, arr: id, coder: id) -> id {
    let class: Class = msg![env; coder class];
    let keyed_unarch_class: Class = msg_class![env; NSKeyedUnarchiver class];
    let nib_archive_class: Class = msg_class![env; _tapHLE_NIBArchiveDecoder class];
    // It seems that every NSArray item in an NSKeyedArchiver plist looks like:
    // {
    //   "$class" => (uid of NSArray class goes here),
    //   "NS.objects" => [
    //     // objects here
    //   ]
    // }
    // Presumably we need to call a `decodeFooBarForKey:` method on the NSCoder
    // here, passing in an NSString for "NS.objects". There is no method for
    // arrays though (maybe it's `decodeObjectForKey:`), and in any case
    // allocating an NSString here would be inconvenient, so let's just take a
    // shortcut.
    let objects = if env.objc.class_is_subclass_of(class, keyed_unarch_class) {
        ns_keyed_unarchiver::decode_current_array(env, coder)
    } else if env.objc.class_is_subclass_of(class, nib_archive_class) {
        _nib_archive_decoder::decode_current_array(env, coder)
    } else {
        unimplemented!()
    };

    let host_object: &mut ArrayHostObject = env.objc.borrow_mut(arr);
    assert!(host_object.array.is_empty());
    host_object.array = objects; // objects are already retained
    arr
}

fn encode_with_coder_inner(env: &mut Environment, arr: id, coder: id) {
    let host_obj: ArrayHostObject = std::mem::take(env.objc.borrow_mut(arr));
    let mut encoded_vals = vec![];
    for v in &host_obj.array {
        // TODO: support other type of coders, not only NSKeyedArchiver
        let vv = encode_object(env, coder, *v);
        encoded_vals.push(plist::Value::Uid(vv));
    }
    *env.objc.borrow_mut(arr) = host_obj;

    let scope = get_value_to_encode_for_current_key(env, coder);
    scope.insert("NS.objects".to_string(), plist::Value::Array(encoded_vals));
}
