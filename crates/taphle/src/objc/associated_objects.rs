/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Associated objects (`objc_setAssociatedObject` and friends, iOS 3.1+).

use super::{id, msg, nil, release, retain, ObjC};
use crate::dyld::{export_c_func, FunctionExports};
use crate::mem::ConstVoidPtr;
use crate::Environment;

/// Key, value, and whether we hold a reference to the value.
pub(super) type Association = (ConstVoidPtr, id, bool);

// `objc_AssociationPolicy`. The atomic variants add 0x300, which has no
// observable meaning here.
const OBJC_ASSOCIATION_ASSIGN: u32 = 0;
const OBJC_ASSOCIATION_COPY_NONATOMIC: u32 = 3;

impl ObjC {
    /// Forget every association of a deallocated object, returning the values
    /// the caller must release. Without this, a new object at the same address
    /// would inherit the old one's associations.
    pub fn take_associated_objects(&mut self, owner: id) -> Vec<id> {
        self.associated_objects
            .remove(&owner)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, value, owned)| owned.then_some(value))
            .collect()
    }
}

fn objc_setAssociatedObject(
    env: &mut Environment,
    object: id,
    key: ConstVoidPtr,
    value: id,
    policy: u32,
) {
    if object == nil {
        return;
    }
    let policy = policy & 0xff;
    let owned = policy != OBJC_ASSOCIATION_ASSIGN;
    // Take the new reference before dropping the old one: they may be equal.
    let value: id = match policy {
        OBJC_ASSOCIATION_ASSIGN => value,
        OBJC_ASSOCIATION_COPY_NONATOMIC => msg![env; value copy],
        _ => retain(env, value),
    };
    let entries = env.objc.associated_objects.entry(object).or_default();
    let old = entries
        .iter()
        .position(|&(k, _, _)| k == key)
        .map(|index| entries.swap_remove(index));
    if value != nil {
        entries.push((key, value, owned));
    }
    if let Some((_, old, true)) = old {
        release(env, old);
    }
}

fn objc_getAssociatedObject(env: &mut Environment, object: id, key: ConstVoidPtr) -> id {
    env.objc
        .associated_objects
        .get(&object)
        .and_then(|entries| entries.iter().find(|&&(k, _, _)| k == key))
        .map_or(nil, |&(_, value, _)| value)
}

fn objc_removeAssociatedObjects(env: &mut Environment, object: id) {
    for value in env.objc.take_associated_objects(object) {
        release(env, value);
    }
}

pub(super) const FUNCTIONS: FunctionExports = &[
    export_c_func!(objc_setAssociatedObject(_, _, _, _)),
    export_c_func!(objc_getAssociatedObject(_, _)),
    export_c_func!(objc_removeAssociatedObjects(_)),
];
