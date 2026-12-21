/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSOperation`, `NSInvocationOperation`, and `NSOperationQueue`.
//!
//! The queue currently executes work synchronously. This is less concurrent
//! than iPhone OS, but it preserves operation ordering and lifecycle semantics
//! while making the common operation-based loading pattern functional.

use super::ns_array;
use super::{NSInteger, NSUInteger};
use crate::abi::CallFromHost;
use crate::objc::{
    autorelease, block_invoke_function, id, msg, msg_class, msg_send_no_type_checking, nil,
    objc_classes, release, retain, ClassExports, HostObject, NSZonePtr, SEL,
};
use std::time::Duration;

/// The `+mainQueue` singleton, which must be the same object every time an app
/// asks for it: apps compare against it to decide whether they are already on
/// the main queue.
#[derive(Default)]
pub struct State {
    /// `NSOperationQueue*`
    main_queue: Option<id>,
}

struct NSOperationHostObject {
    cancelled: bool,
    executing: bool,
    finished: bool,
    invocation: Option<OperationInvocation>,
    /// Operations that must finish before this one, retained as NSOperation
    /// does. This queue runs operations synchronously, so the ordering is
    /// enforced in `-start` rather than by a scheduler.
    dependencies: Vec<id>,
    /// `NSBlockOperation` execution blocks, copied to the heap.
    blocks: Vec<id>,
}
impl HostObject for NSOperationHostObject {}

#[derive(Clone, Copy)]
enum OperationInvocation {
    TargetSelectorObject(id, SEL, id),
    NSInvocation(id),
}

struct NSOperationQueueHostObject {
    max_concurrent_operation_count: NSInteger,
    suspended: bool,
    /// Operations added while suspended, retained until they run or are
    /// cancelled. `NSOperation*`.
    pending: Vec<id>,
    /// Operations which have been started but whose work carries on after
    /// `-start` returned, i.e. "concurrent" operations that manage their own
    /// thread. `NSOperation*`, retained.
    running: Vec<id>,
}
impl HostObject for NSOperationQueueHostObject {}

/// Block the current thread, letting others run, until an operation reports
/// that it is finished.
fn wait_for_operation(env: &mut crate::Environment, operation: id) {
    loop {
        let finished: bool = msg![env; operation isFinished];
        if finished {
            break;
        }
        env.sleep(Duration::from_millis(1));
    }
}

/// Start an operation the queue holds a reference to.
fn run_operation(env: &mut crate::Environment, queue: id, operation: id) {
    () = msg![env; operation start];
    let finished: bool = msg![env; operation isFinished];
    if finished {
        release(env, operation);
    } else {
        env.objc
            .borrow_mut::<NSOperationQueueHostObject>(queue)
            .running
            .push(operation);
    }
}

/// Forget operations that have finished in the meantime.
fn prune_running(env: &mut crate::Environment, queue: id) {
    let running = env
        .objc
        .borrow::<NSOperationQueueHostObject>(queue)
        .running
        .clone();
    for operation in running {
        let finished: bool = msg![env; operation isFinished];
        if !finished {
            continue;
        }
        let running = &mut env
            .objc
            .borrow_mut::<NSOperationQueueHostObject>(queue)
            .running;
        // Another thread may have got here first.
        if let Some(index) = running.iter().position(|&other| other == operation) {
            running.remove(index);
            release(env, operation);
        }
    }
}

fn alloc_operation(env: &mut crate::Environment, class: crate::objc::Class) -> id {
    let host_object = NSOperationHostObject {
        cancelled: false,
        executing: false,
        finished: false,
        invocation: None,
        dependencies: Vec::new(),
        blocks: Vec::new(),
    };
    env.objc
        .alloc_object(class, Box::new(host_object), &mut env.mem)
}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSOperation: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    alloc_operation(env, this)
}

// Dependencies. A real queue waits for them and only then reports the
// operation ready; this queue runs an operation the moment it is added, so the
// promise that matters — a dependency runs first — is kept in `-start`.
- (())addDependency:(id)operation { // NSOperation*
    if operation == nil || operation == this {
        return;
    }
    retain(env, operation);
    env.objc
        .borrow_mut::<NSOperationHostObject>(this)
        .dependencies
        .push(operation);
}

- (())removeDependency:(id)operation { // NSOperation*
    let dependencies = &mut env
        .objc
        .borrow_mut::<NSOperationHostObject>(this)
        .dependencies;
    let Some(index) = dependencies.iter().position(|&d| d == operation) else {
        return;
    };
    dependencies.remove(index);
    release(env, operation);
}

- (id)dependencies {
    let dependencies = env
        .objc
        .borrow::<NSOperationHostObject>(this)
        .dependencies
        .clone();
    for dependency in &dependencies {
        retain(env, *dependency);
    }
    let array = ns_array::from_vec(env, dependencies);
    autorelease(env, array)
}

- (())start {
    // Anything this operation depends on runs first, which is the whole of what
    // a dependency promises. One already finished is skipped.
    let dependencies = env
        .objc
        .borrow::<NSOperationHostObject>(this)
        .dependencies
        .clone();
    for dependency in dependencies {
        let finished: bool = msg![env; dependency isFinished];
        if !finished {
            let executing: bool = msg![env; dependency isExecuting];
            if !executing {
                () = msg![env; dependency start];
            }
            wait_for_operation(env, dependency);
        }
    }

    let cancelled = env.objc.borrow::<NSOperationHostObject>(this).cancelled;
    if cancelled {
        env.objc.borrow_mut::<NSOperationHostObject>(this).finished = true;
        return;
    }

    env.objc.borrow_mut::<NSOperationHostObject>(this).executing = true;
    () = msg![env; this main];
    let host = env.objc.borrow_mut::<NSOperationHostObject>(this);
    host.executing = false;
    host.finished = true;
}

- (())main {
    let invocation = env.objc.borrow::<NSOperationHostObject>(this).invocation;
    match invocation {
        Some(OperationInvocation::TargetSelectorObject(target, selector, object)) => {
            () = msg_send_no_type_checking(env, (target, selector, object));
        }
        Some(OperationInvocation::NSInvocation(invocation)) => {
            () = msg![env; invocation invoke];
        }
        None => {}
    }
}

// Priorities only matter to a scheduler choosing between threads. Operations
// run synchronously here, so they are accepted and have no effect.
- (())setThreadPriority:(f64)_priority {
}

- (f64)threadPriority {
    0.5
}

- (())setQueuePriority:(NSInteger)_priority {
}

- (NSInteger)queuePriority {
    0 // NSOperationQueuePriorityNormal
}

- (())cancel {
    env.objc.borrow_mut::<NSOperationHostObject>(this).cancelled = true;
}

- (bool)isCancelled {
    env.objc.borrow::<NSOperationHostObject>(this).cancelled
}

- (bool)isExecuting {
    env.objc.borrow::<NSOperationHostObject>(this).executing
}

- (bool)isFinished {
    env.objc.borrow::<NSOperationHostObject>(this).finished
}

- (bool)isConcurrent {
    false
}

- (bool)isReady {
    !env.objc.borrow::<NSOperationHostObject>(this).executing
}

- (())waitUntilFinished {
    wait_for_operation(env, this);
}

- (())dealloc {
    let dependencies = std::mem::take(
        &mut env
            .objc
            .borrow_mut::<NSOperationHostObject>(this)
            .dependencies,
    );
    for dependency in dependencies {
        release(env, dependency);
    }
    let blocks = std::mem::take(&mut env.objc.borrow_mut::<NSOperationHostObject>(this).blocks);
    for block in blocks {
        release(env, block);
    }
    if let Some(invocation) = env.objc.borrow::<NSOperationHostObject>(this).invocation {
        match invocation {
            OperationInvocation::TargetSelectorObject(target, _selector, object) => {
                release(env, target);
                release(env, object);
            }
            OperationInvocation::NSInvocation(invocation) => release(env, invocation),
        }
    }
    env.objc.dealloc_object(this, &mut env.mem)
}

@end

@implementation NSInvocationOperation: NSOperation

+ (id)allocWithZone:(NSZonePtr)_zone {
    alloc_operation(env, this)
}

- (id)initWithTarget:(id)target selector:(SEL)selector object:(id)object {
    retain(env, target);
    retain(env, object);
    env.objc.borrow_mut::<NSOperationHostObject>(this).invocation =
        Some(OperationInvocation::TargetSelectorObject(target, selector, object));
    this
}

- (id)initWithInvocation:(id)invocation { // NSInvocation *
    retain(env, invocation);
    env.objc.borrow_mut::<NSOperationHostObject>(this).invocation =
        Some(OperationInvocation::NSInvocation(invocation));
    this
}

- (id)result {
    // Return values are not captured yet. Void invocation operations, which are
    // the common loading use case on early iPhone OS, are fully supported.
    nil
}

@end

@implementation NSBlockOperation: NSOperation

+ (id)allocWithZone:(NSZonePtr)_zone {
    alloc_operation(env, this)
}

+ (id)blockOperationWithBlock:(id)block { // void (^)(void)
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new init];
    () = msg![env; new addExecutionBlock:block];
    autorelease(env, new)
}

- (())addExecutionBlock:(id)block { // void (^)(void)
    if block == nil {
        return;
    }
    // A block starts out on the stack; copy it so it is still there when the
    // operation runs.
    let block: id = msg![env; block copy];
    env.objc
        .borrow_mut::<NSOperationHostObject>(this)
        .blocks
        .push(block);
}

- (())main {
    let blocks = env.objc.borrow::<NSOperationHostObject>(this).blocks.clone();
    for block in blocks {
        if block == nil {
            // skipping a null block
            continue;
        }
        let invoke = block_invoke_function(env, block);
        () = invoke.call_from_host(env, (block,));
    }
}

@end


@implementation NSOperationQueue: NSObject

// The queue bound to the main thread. tapHLE has no separate main-queue
// scheduling, so this is an ordinary queue that happens to be a singleton —
// operations added to it run the same way they do on any other. Apps reach for
// it constantly to hop work back to the main thread, which is why its absence
// stopped seven apps in a 1501-app survey before they reached their own code.
+ (id)mainQueue {
    if let Some(existing) = env.framework_state.foundation.ns_operation.main_queue {
        return existing;
    }
    let queue: id = msg![env; this new];
    env.framework_state.foundation.ns_operation.main_queue = Some(queue);
    queue
}

+ (id)currentQueue {
    msg_class![env; NSOperationQueue mainQueue]
}

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = NSOperationQueueHostObject {
        // NSOperationQueueDefaultMaxConcurrentOperationCount
        max_concurrent_operation_count: -1,
        suspended: false,
        pending: Vec::new(),
        running: Vec::new(),
    };
    env.objc.alloc_object(this, Box::new(host_object), &mut env.mem)
}

- (())setMaxConcurrentOperationCount:(NSInteger)count {
    env.objc
        .borrow_mut::<NSOperationQueueHostObject>(this)
        .max_concurrent_operation_count = count;
}

- (NSInteger)maxConcurrentOperationCount {
    env.objc
        .borrow::<NSOperationQueueHostObject>(this)
        .max_concurrent_operation_count
}

- (())addOperationWithBlock:(id)block { // void (^)(void)
    let operation: id = msg_class![env; NSBlockOperation blockOperationWithBlock:block];
    () = msg![env; this addOperation:operation];
}

- (())addOperation:(id)operation {
    retain(env, operation);
    if env.objc.borrow::<NSOperationQueueHostObject>(this).suspended {
        // A suspended queue accepts operations but starts none of them. Keep
        // the reference until it runs; -setSuspended:NO drains the list.
        env.objc
            .borrow_mut::<NSOperationQueueHostObject>(this)
            .pending
            .push(operation);
        return;
    }
    prune_running(env, this);
    run_operation(env, this, operation);
}

// This queue starts operations synchronously in -addOperation:, so "suspended"
// is the only state in which one can be waiting to start.
- (bool)isSuspended {
    env.objc.borrow::<NSOperationQueueHostObject>(this).suspended
}

- (())setSuspended:(bool)suspended {
    let host_object = env.objc.borrow_mut::<NSOperationQueueHostObject>(this);
    let was_suspended = std::mem::replace(&mut host_object.suspended, suspended);
    if !was_suspended || suspended {
        return;
    }
    // Resuming: run everything that arrived while suspended, in order. Take
    // the list first, because starting an operation reenters guest code that
    // may add more.
    let pending = std::mem::take(
        &mut env.objc.borrow_mut::<NSOperationQueueHostObject>(this).pending,
    );
    for operation in pending {
        run_operation(env, this, operation);
    }
}

- (id)operations {
    prune_running(env, this);
    let host_object = env.objc.borrow::<NSOperationQueueHostObject>(this);
    let pending = [host_object.running.as_slice(), &host_object.pending].concat();
    let array: id = msg_class![env; NSMutableArray array];
    for operation in pending {
        () = msg![env; array addObject:operation];
    }
    array
}

- (NSUInteger)operationCount {
    prune_running(env, this);
    let host_object = env.objc.borrow::<NSOperationQueueHostObject>(this);
    (host_object.pending.len() + host_object.running.len()) as NSUInteger
}

- (())cancelAllOperations {
    let pending = std::mem::take(
        &mut env.objc.borrow_mut::<NSOperationQueueHostObject>(this).pending,
    );
    for operation in pending {
        () = msg![env; operation cancel];
        release(env, operation);
    }
    let running = env.objc.borrow::<NSOperationQueueHostObject>(this).running.clone();
    for operation in running {
        () = msg![env; operation cancel];
    }
}

- (())waitUntilAllOperationsAreFinished {
    // The guest may release the queue on another thread while we wait.
    retain(env, this);
    loop {
        prune_running(env, this);
        if env.objc.borrow::<NSOperationQueueHostObject>(this).running.is_empty() {
            break;
        }
        env.sleep(Duration::from_millis(1));
    }
    release(env, this);
}

- (())dealloc {
    let host_object = env.objc.borrow_mut::<NSOperationQueueHostObject>(this);
    let mut operations = std::mem::take(&mut host_object.pending);
    operations.append(&mut host_object.running);
    for operation in operations {
        release(env, operation);
    }
    env.objc.dealloc_object(this, &mut env.mem)
}

@end


};
