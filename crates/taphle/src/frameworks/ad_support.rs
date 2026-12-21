/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! AdSupport framework.
//!
//! Apps ask `ASIdentifierManager` for the advertising identifier and for
//! whether the user has limited ad tracking. tapHLE reports that tracking is
//! off and gives no identifier (nil), which is a state every app must handle.

use crate::dyld::HostDylib;
use crate::objc::{autorelease, id, msg, nil, objc_classes, ClassExports};

pub const DYLIB: HostDylib = HostDylib {
    path: "/System/Library/Frameworks/AdSupport.framework/AdSupport",
    aliases: &[],
    class_exports: &[CLASSES],
    constant_exports: &[],
    function_exports: &[],
};

const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation ASIdentifierManager: NSObject

+ (id)sharedManager {
    let manager: id = msg![env; this new];
    autorelease(env, manager)
}

- (id)advertisingIdentifier {
    // TODO: return an NSUUID once tapHLE has one
    nil
}

- (bool)isAdvertisingTrackingEnabled {
    false
}

@end

};
