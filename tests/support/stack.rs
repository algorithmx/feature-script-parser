//! Runs probes in a child process on the documented stack, and measures the
//! native stack a traversal uses. Not a test itself: the limit tests include
//! it, as they include `std_dir.rs`.
//!
//! ```ignore
//! #[path = "../../../tests/support/stack.rs"]
//! mod stack;
//! ```
//!
//! A stack overflow cannot be caught: it ends the whole process, and on a
//! desktop Linux the crash handler (Apport) then takes about a second per
//! crash, whatever the core limit is. The limit tests therefore never *search*
//! for the overflow point:
//!
//! * [`child`] re-runs the test binary with only one test selected, an
//!   environment variable naming the child mode, and the probe to run, on a
//!   main thread of [`DOCUMENTED_STACK`] (`ulimit -s`). A probe that did
//!   overflow killed the child, which is how a regression shows up: as a
//!   failed test, once.
//! * [`used`] measures instead of trying: it runs the probe on a thread with a
//!   large stack that was filled first with a sentinel pattern, then reads the
//!   stack back (through `/proc/self/mem`: safe code, Linux only) and reports
//!   how deep the probe reached, in bytes. Nothing overflows unless a probe
//!   outgrows even that large stack.
//!
//! With `FS_LIMITS_MEASURE=1` the limit tests print each probe's figure as
//! `FS_LIMIT_MEASURE <bytes> <probe>` (debug and release builds differ: run
//! both) and assert nothing but that the probe ran.
//!
// The limit tests of four crates include this file, each using the part it
// needs; what one crate leaves unused is another's tool.
#![allow(dead_code)]

use std::io::{Read, Seek, SeekFrom};
use std::process::{Command, ExitStatus};

/// Environment variable that puts a test binary into child mode.
pub const CHILD_VAR: &str = "FS_LIMIT_CHILD";
/// Set (to anything) to print every probe's measured stack instead of asserting.
pub const MEASURE_VAR: &str = "FS_LIMITS_MEASURE";

/// The stack the limits are chosen for: 2 MiB, what Rust gives a spawned
/// thread by default (so a test thread, or a library caller's worker). The
/// `fscript` binary's main thread has 8 MiB on Linux and macOS (docs/
/// MEMORY_AUDIT.md).
pub const DOCUMENTED_STACK: usize = 2 * 1024 * 1024;

/// What the deepest input a limit accepts may use of [`DOCUMENTED_STACK`]:
/// three quarters, in a debug build as in release. The rest is the caller's:
/// the frames below the library call, and whatever walks the result.
pub fn budget() -> usize {
    DOCUMENTED_STACK / 4 * 3
}

/// Stack [`used`] measures on. It only has to exceed what any probe can use.
const MEASURING_STACK: usize = 32 * 1024 * 1024;
/// Bytes of sentinel per filler frame: the resolution of the figure.
const FRAME: usize = 1024;
/// Kept untouched between the deepest filler frame and the thread's guard page.
const MARGIN: usize = 256 * 1024;
const SENTINEL: u8 = 0xA5;

/// Run `body` on a fresh thread with a stack of `bytes`: `None` if the thread
/// could not be started or `body` panicked.
pub fn on_stack<T: Send>(bytes: usize, body: impl FnOnce() -> T + Send) -> Option<T> {
    std::thread::scope(|s| std::thread::Builder::new().stack_size(bytes).spawn_scoped(s, body).ok()?.join().ok())
}

/// A probe's result and the stack it used to get it.
pub struct Used<T> {
    pub value: T,
    /// Bytes of stack between the top frame and the deepest one the probe
    /// wrote to.
    pub bytes: usize,
}

/// Run `body` on a large thread and report how much stack it used, or `None`
/// where the stack cannot be read back (not Linux).
pub fn used<T: Send>(body: impl FnOnce() -> T + Send) -> Option<Used<T>> {
    if !std::path::Path::new("/proc/self/mem").exists() {
        return None;
    }
    on_stack(MEASURING_STACK, move || {
        let frames = fill();
        let value = body();
        Some(Used { value, bytes: watermark(&frames)? })
    })?
}

/// Fill the current thread's stack with the sentinel, top down to [`MARGIN`]
/// above its end, and return the filled ranges as plain addresses, top first.
/// The filler's own frames are gone when it returns; nothing has written over
/// them.
fn fill() -> Vec<(usize, usize)> {
    let first = [SENTINEL; FRAME];
    let bottom = first.as_ptr().addr().saturating_sub(MEASURING_STACK.saturating_sub(MARGIN));
    std::hint::black_box(&first);
    let mut frames = Vec::new();
    fill_to(bottom, &mut frames);
    frames
}

fn fill_to(bottom: usize, frames: &mut Vec<(usize, usize)>) {
    let buf = [SENTINEL; FRAME];
    let addr = buf.as_ptr().addr();
    // How far the next frame is below this one; unknown for the first step,
    // so assume the worst.
    let stride = frames.last().map_or(FRAME * 5, |f| f.0.saturating_sub(addr)).max(FRAME * 5);
    frames.push((addr, FRAME));
    // One stride of filler, and room for a stride of uncertainty, above the margin.
    if addr.saturating_sub(stride.saturating_mul(2)) > bottom {
        fill_to(bottom, frames);
    }
    // Not a tail call: every frame keeps its sentinel where it was put.
    std::hint::black_box(&buf);
}

/// Bytes between the top frame and the lowest byte of sentinel any later
/// frame overwrote. Every filled frame is checked: a frame with a large stack
/// slot it never writes leaves an intact island deeper than its own depth, so
/// the first intact frame from the top is not the end of the used region. The
/// scan itself runs at the top of the stack, which is already counted as used.
fn watermark(frames: &[(usize, usize)]) -> Option<usize> {
    let top = frames.first()?.0;
    let bottom = frames.last()?.0;
    let mut mem = std::fs::File::open("/proc/self/mem").ok()?;
    mem.seek(SeekFrom::Start(u64::try_from(bottom).ok()?)).ok()?;
    let span = top.saturating_sub(bottom).saturating_add(FRAME);
    let mut stack = vec![0u8; span];
    mem.read_exact(&mut stack).ok()?;
    let mut lowest = top;
    for &(addr, _) in frames {
        let from = addr.saturating_sub(bottom);
        let frame = stack.get(from..from.saturating_add(FRAME))?;
        if let Some(offset) = frame.iter().position(|&b| b != SENTINEL) {
            lowest = lowest.min(addr.saturating_add(offset));
        }
    }
    Some(top.saturating_sub(lowest))
}

/// What a child-mode run was asked to do.
pub struct Probe {
    /// `FS_LIMIT_PROBE`: free-form for the test.
    pub spec: String,
}

/// Child mode for the test named `tag`: what to run, or `None` in the parent
/// (or in a child spawned for another test).
pub fn child_probe(tag: &str) -> Option<Probe> {
    if std::env::var(CHILD_VAR).as_deref() != Ok(tag) {
        return None;
    }
    Some(Probe { spec: std::env::var("FS_LIMIT_PROBE").unwrap_or_default() })
}

/// The child reports with this line; the parent reads it back.
pub fn result(text: &str) {
    println!("FS_LIMIT_RESULT {text}");
}

/// Re-run the test `name` of this binary in a child, in mode `tag`, running
/// `spec` on a main thread of [`DOCUMENTED_STACK`]. Returns the exit status
/// and the child's `FS_LIMIT_RESULT` lines, or `None` if the child could not
/// be started.
pub fn child(name: &str, tag: &str, spec: &str) -> Option<(ExitStatus, Vec<String>)> {
    let exe = std::env::current_exe().ok()?;
    let mut cmd = Command::new(exe);
    cmd.args(["--exact", name, "--nocapture", "--test-threads=1"]).env(CHILD_VAR, tag).env("FS_LIMIT_PROBE", spec);
    let out = on_documented_stack(&cmd).env_remove(MEASURE_VAR).output().ok()?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    // The harness prints the test's name on the same line as its first output.
    let lines = text
        .split("FS_LIMIT_RESULT ")
        .skip(1)
        .map(|rest| rest.split('\n').next().unwrap_or_default().trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    Some((out.status, lines))
}

/// Stack the probe `spec` used in a child (it printed the figure), or `None`
/// when the child failed or measured nothing.
pub fn used_in_child(name: &str, tag: &str, spec: &str) -> Option<usize> {
    let (status, lines) = child(name, tag, spec)?;
    if !status.success() {
        return None;
    }
    lines.first()?.split(' ').next()?.parse().ok()
}

/// Whether the measurement table was asked for.
pub fn measuring() -> bool {
    std::env::var_os(MEASURE_VAR).is_some()
}

/// Run a command to completion and return its exit status with everything it
/// wrote to the standard output and error, either way it exited (`None` if
/// the command could not be started).
pub fn output_of(cmd: &mut Command) -> Option<(ExitStatus, String)> {
    let out = cmd.output().ok()?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Some((out.status, text))
}

/// `cmd`, to run after `ulimit -s <kib>`: its main thread gets a stack of
/// `kib` KiB. That is the stack of the `fscript` binary, where a library
/// caller's is the thread it evaluates on.
pub fn main_thread_stack(kib: usize, cmd: &Command) -> Command {
    let mut sh = Command::new("sh");
    sh.arg("-c").arg("ulimit -s \"$1\" && shift && exec \"$@\"").arg("fs").arg(kib.to_string());
    sh.arg(cmd.get_program()).args(cmd.get_args()).envs(cmd.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))));
    if let Some(dir) = cmd.get_current_dir() {
        sh.current_dir(dir);
    }
    sh
}

/// `cmd` on a main thread of [`DOCUMENTED_STACK`].
pub fn on_documented_stack(cmd: &Command) -> Command {
    main_thread_stack(DOCUMENTED_STACK / 1024, cmd)
}
