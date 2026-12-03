//! The driver bundle runs before the first device can be listed, so anything
//! slow at its top level is time the user spends looking at an empty window.

use std::time::{Duration, Instant};

use rquickjs::{Context, Runtime};

const BUNDLE: &str = include_str!("../js/dist/bundle.js");

/// Takes well under a second; the limit leaves room for a slow build machine
/// while still catching the 55-second regression this guards against.
const LIMIT: Duration = Duration::from_secs(8);

#[test]
fn the_driver_bundle_loads_quickly() {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        // Just enough of the host for the top level to run.
        ctx.eval::<(), _>(
            "globalThis.__host = { platform: 'windows', log() {}, \
             sleep() { return new Promise(() => {}); }, invoke() { return new Promise(() => {}); } };",
        )
        .unwrap();
        let started = Instant::now();
        ctx.eval::<(), _>(BUNDLE).expect("the bundle runs");
        let took = started.elapsed();
        assert!(took < LIMIT, "the driver bundle took {took:.1?} to load");
    });
}

#[test]
fn local_storage_reads_and_writes_the_host_file() {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        // A host whose "file" already holds one key, and records each save.
        ctx.eval::<(), _>(
            "globalThis.__saved = []; \
             globalThis.__host = { platform: 'windows', log() {}, \
             sleep() { return new Promise(() => {}); }, invoke() { return new Promise(() => {}); }, \
             storageLoad() { return JSON.stringify({ kept: 'yes', bad: 5 }); }, \
             storageSave(json) { __saved.push(json); } };",
        )
        .unwrap();
        ctx.eval::<(), _>(BUNDLE).expect("the bundle runs");
        let check = |script: &str| ctx.eval::<bool, _>(script).unwrap_or_else(|e| panic!("{script}: {e}"));
        assert!(check("__saved.length === 0"), "nothing is written until something changes");
        assert!(check("localStorage.getItem('kept') === 'yes'"));
        assert!(check("localStorage.getItem('bad') === null"), "non-string values are dropped");
        assert!(check("localStorage.getItem('missing') === null"));
        assert!(check("localStorage.setItem('dpi', 3200); localStorage.getItem('dpi') === '3200'"));
        assert!(check("JSON.parse(__saved.at(-1)).dpi === '3200' && JSON.parse(__saved.at(-1)).kept === 'yes'"));
        assert!(check("localStorage.length === 2"));
        assert!(check("localStorage.removeItem('dpi'); localStorage.getItem('dpi') === null && !('dpi' in JSON.parse(__saved.at(-1)))"));
    });
}

#[test]
fn local_storage_survives_an_unreadable_file() {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        ctx.eval::<(), _>(
            "globalThis.__host = { platform: 'windows', log() {}, \
             sleep() { return new Promise(() => {}); }, invoke() { return new Promise(() => {}); }, \
             storageLoad() { return '{not json'; }, storageSave() {} };",
        )
        .unwrap();
        ctx.eval::<(), _>(BUNDLE).expect("the bundle runs");
        assert!(ctx.eval::<bool, _>("localStorage.getItem('x') === null && localStorage.length === 0").unwrap());
    });
}
