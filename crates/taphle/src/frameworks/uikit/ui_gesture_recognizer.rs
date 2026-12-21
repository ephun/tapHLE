/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `UIGestureRecognizer` and `UITapGestureRecognizer`.
//!
//! Only single taps with one finger are recognized. Recognition happens
//! alongside normal touch delivery: the view still receives its touches, rather
//! than having them cancelled as UIKit does by default.

use crate::frameworks::core_graphics::CGPoint;
use crate::frameworks::foundation::{NSInteger, NSUInteger};
use crate::objc::{
    id, msg, msg_class, msg_send_no_type_checking, nil, objc_classes, release, retain, Class,
    ClassExports, HostObject, NSZonePtr, SEL,
};
use crate::Environment;

/// How far a finger may wander before a touch is no longer a tap, in points.
const TAP_MOVEMENT_LIMIT: f32 = 10.0;

const UIGestureRecognizerStatePossible: NSInteger = 0;
const UIGestureRecognizerStateEnded: NSInteger = 3;

struct UIGestureRecognizerHostObject {
    /// Weak references, like UIKit's.
    targets: Vec<(id, SEL)>,
    /// Weak reference: the view owns its recognizers.
    view: id,
    /// Weak reference.
    delegate: id,
    enabled: bool,
    state: NSInteger,
    /// In window co-ordinates.
    location: CGPoint,
    taps_required: NSUInteger,
    touches_required: NSUInteger,
}
impl HostObject for UIGestureRecognizerHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation UIGestureRecognizer: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(UIGestureRecognizerHostObject {
        targets: Vec::new(),
        view: nil,
        delegate: nil,
        enabled: true,
        state: UIGestureRecognizerStatePossible,
        location: CGPoint { x: 0.0, y: 0.0 },
        taps_required: 1,
        touches_required: 1,
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (id)initWithTarget:(id)target action:(SEL)action {
    () = msg![env; this addTarget:target action:action];
    this
}

- (())addTarget:(id)target action:(SEL)action {
    if target != nil && !action.is_null() {
        env.objc
            .borrow_mut::<UIGestureRecognizerHostObject>(this)
            .targets
            .push((target, action));
    }
}

- (id)view {
    env.objc.borrow::<UIGestureRecognizerHostObject>(this).view
}

- (id)delegate {
    env.objc.borrow::<UIGestureRecognizerHostObject>(this).delegate
}
- (())setDelegate:(id)delegate {
    env.objc.borrow_mut::<UIGestureRecognizerHostObject>(this).delegate = delegate;
}

- (bool)isEnabled {
    env.objc.borrow::<UIGestureRecognizerHostObject>(this).enabled
}
- (())setEnabled:(bool)enabled {
    env.objc.borrow_mut::<UIGestureRecognizerHostObject>(this).enabled = enabled;
}

- (NSInteger)state {
    env.objc.borrow::<UIGestureRecognizerHostObject>(this).state
}

- (())setCancelsTouchesInView:(bool)_cancels {
    // Touches are never cancelled, see the module documentation.
}

- (CGPoint)locationInView:(id)view {
    let location = env.objc.borrow::<UIGestureRecognizerHostObject>(this).location;
    if view == nil {
        return location;
    }
    msg![env; view convertPoint:location fromView:nil]
}

@end

@implementation UITapGestureRecognizer: UIGestureRecognizer

- (NSUInteger)numberOfTapsRequired {
    env.objc.borrow::<UIGestureRecognizerHostObject>(this).taps_required
}
- (())setNumberOfTapsRequired:(NSUInteger)taps {
    env.objc.borrow_mut::<UIGestureRecognizerHostObject>(this).taps_required = taps;
}
- (NSUInteger)numberOfTouchesRequired {
    env.objc.borrow::<UIGestureRecognizerHostObject>(this).touches_required
}
- (())setNumberOfTouchesRequired:(NSUInteger)touches {
    env.objc.borrow_mut::<UIGestureRecognizerHostObject>(this).touches_required = touches;
}

@end

};

pub(super) fn set_view(env: &mut Environment, recognizer: id, view: id) {
    env.objc
        .borrow_mut::<UIGestureRecognizerHostObject>(recognizer)
        .view = view;
}

/// Called when a lone finger that went down at `start` in `view` was lifted at
/// `end` (both in window co-ordinates).
pub(super) fn handle_possible_tap(env: &mut Environment, view: id, start: CGPoint, end: CGPoint) {
    if (end.x - start.x).hypot(end.y - start.y) > TAP_MOVEMENT_LIMIT {
        return;
    }
    let tap_class: Class = msg_class![env; UITapGestureRecognizer class];
    let mut current = view;
    while current != nil {
        let mut recognized = false;
        for recognizer in super::ui_view::gesture_recognizers(env, current) {
            let &UIGestureRecognizerHostObject {
                ref targets,
                enabled,
                taps_required,
                touches_required,
                ..
            } = env.objc.borrow(recognizer);
            let targets = targets.clone();
            if !enabled
                || taps_required != 1
                || touches_required != 1
                || !msg![env; recognizer isKindOfClass:tap_class]
            {
                continue;
            }
            recognized = true;
            retain(env, recognizer);
            {
                let host_object = env
                    .objc
                    .borrow_mut::<UIGestureRecognizerHostObject>(recognizer);
                host_object.state = UIGestureRecognizerStateEnded;
                host_object.location = end;
            }
            for (target, action) in targets {
                // The action may take the recognizer or no argument at all.
                () = msg_send_no_type_checking(env, (target, action, recognizer));
            }
            env.objc
                .borrow_mut::<UIGestureRecognizerHostObject>(recognizer)
                .state = UIGestureRecognizerStatePossible;
            release(env, recognizer);
        }
        if recognized {
            return;
        }
        current = msg![env; current superview];
    }
}
