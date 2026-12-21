/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSTimeZone`.

use crate::frameworks::foundation::{ns_string, NSInteger};
use crate::objc::{autorelease, id, nil, release, retain, ClassExports, HostObject, NSZonePtr};
use crate::{msg, objc_classes};

#[derive(Default)]
pub struct State {
    system_time_zone: Option<id>,
}

struct NSTimeZoneHostObject {
    // NSString*
    time_zone: id,
}
impl HostObject for NSTimeZoneHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSTimeZone: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(NSTimeZoneHostObject {
        time_zone: nil,
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

+ (id)timeZoneWithName:(id)tz_name {
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithName:tz_name];
    autorelease(env, new)
}

+ (id)timeZoneWithAbbreviation:(id)abbreviation {
    if abbreviation == nil {
        return nil;
    }

    let text = ns_string::to_rust_string(env, abbreviation);
    let name: id = match text.as_ref() {
        "UTC" | "GMT" => ns_string::get_static_str(env, "GMT"),
        _ => abbreviation,
    };

    msg![env; this timeZoneWithName:name]
}

+ (id)localTimeZone {
    // According to docs, `localTimeZone` is not cached in contrast to
    // `systemTimeZone`
    let gmt_tz_name: id = ns_string::get_static_str(env, "GMT");
    msg![env; this timeZoneWithName:gmt_tz_name]
}

+ (id)systemTimeZone {
    if let Some(system_time_zone) = env.framework_state.foundation.ns_time_zone.system_time_zone {
        system_time_zone
    } else {
        let new: id = msg![env; this alloc];
        let gmt_tz_name: id = ns_string::get_static_str(env, "GMT");
        let new: id = msg![env; new initWithName:gmt_tz_name];
        env.framework_state.foundation.ns_time_zone.system_time_zone = Some(new);
        new
    }
}

+ (id)defaultTimeZone {
    // TODO: implement setting a default time zone
    msg![env; this systemTimeZone]
}

- (())dealloc {
    let tz_name = env.objc.borrow_mut::<NSTimeZoneHostObject>(this).time_zone;
    release(env, tz_name);
    env.objc.dealloc_object(this, &mut env.mem)
}

- (id)initWithName:(id)tz_name { // NSString *
    assert_ne!(tz_name, nil);
    retain(env, tz_name);
    env.objc.borrow_mut::<NSTimeZoneHostObject>(this).time_zone = tz_name;
    this
}

- (id)name {
    env.objc.borrow_mut::<NSTimeZoneHostObject>(this).time_zone
}

- (id)abbreviation {
    // TODO: support zone abbreviations
    ns_string::get_static_str(env, "GMT")
}

- (NSInteger)secondsFromGMT {
    // TODO: respect timezone
    0
}

- (id)description {
    // Foundation's format, which apps log and occasionally parse. Built from
    // the accessors so it stays correct as they gain real timezone support.
    let name: id = msg![env; this name];
    let name = ns_string::to_rust_string(env, name).to_string();
    let abbreviation: id = msg![env; this abbreviation];
    let abbreviation = ns_string::to_rust_string(env, abbreviation).to_string();
    let offset: NSInteger = msg![env; this secondsFromGMT];
    let description = format!("{} ({}) offset {}", name, abbreviation, offset);
    let description = ns_string::from_rust_string(env, description);
    autorelease(env, description)
}

// NSCopying implementation
- (id)copyWithZone:(NSZonePtr)_zone {
    retain(env, this)
}

@end

};
