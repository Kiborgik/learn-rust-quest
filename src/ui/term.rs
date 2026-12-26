pub use imp::{enable_ansi, size};
use std::sync::OnceLock;

static LAST_WORDS: OnceLock<String> = OnceLock::new();

pub fn when_stopped(last_words: String) {
    if LAST_WORDS.set(last_words).is_ok() {
        imp::watch_for_stop();
    }
}

fn last_words() -> &'static [u8] {
    LAST_WORDS.get().map_or(&[], String::as_bytes)
}

#[cfg(windows)]
mod imp {
    use core::ffi::c_void;
    use std::io::{Write, stdout};

    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

    #[repr(C)]
    #[derive(Default)]
    struct Coord {
        x: i16,
        y: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct SmallRect {
        left: i16,
        top: i16,
        right: i16,
        bottom: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Info {
        size: Coord,
        cursor: Coord,
        attributes: u16,
        window: SmallRect,
        max_size: Coord,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(n: u32) -> *mut c_void;
        fn GetConsoleMode(h: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: *mut c_void, mode: u32) -> i32;
        fn GetConsoleScreenBufferInfo(h: *mut c_void, info: *mut Info) -> i32;
        fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
    }

    extern "system" fn say_last_words(_event: u32) -> i32 {
        let _ = stdout().write_all(super::last_words());
        let _ = stdout().flush();
        0
    }

    pub fn watch_for_stop() {
        unsafe { SetConsoleCtrlHandler(say_last_words, 1) };
    }

    pub fn enable_ansi() {
        unsafe {
            let h = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut mode = 0;
            if GetConsoleMode(h, &mut mode) != 0 {
                SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }

    pub fn size() -> Option<(usize, usize)> {
        let mut info = Info::default();
        let ok = unsafe { GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info) };
        let (width, height) = (info.window.right - info.window.left + 1, info.window.bottom - info.window.top + 1);
        (ok != 0 && width > 0 && height > 0).then_some((width as usize, height as usize))
    }
}

#[cfg(unix)]
mod imp {
    use std::ffi::{c_int, c_ulong, c_void};

    const STOPS: [c_int; 2] = [2, 15];
    const USUAL_WAY: usize = 0;

    const TIOCGWINSZ: Option<c_ulong> = cfg_select! {
        all(
            target_os = "linux",
            any(
                target_arch = "x86_64",
                target_arch = "x86",
                target_arch = "aarch64",
                target_arch = "arm",
                target_arch = "riscv64"
            )
        ) => Some(0x5413),
        any(target_os = "macos", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd") => {
            Some(0x4008_7468)
        }
        _ => None,
    };

    #[repr(C)]
    #[derive(Default)]
    struct WinSize {
        rows: u16,
        cols: u16,
        x_pixels: u16,
        y_pixels: u16,
    }

    unsafe extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        fn signal(kind: c_int, handler: usize) -> usize;
        fn raise(kind: c_int) -> c_int;
        fn write(fd: c_int, text: *const c_void, length: usize) -> isize;
    }

    extern "C" fn say_last_words(kind: c_int) {
        let text = super::last_words();
        unsafe {
            write(1, text.as_ptr().cast(), text.len());
            signal(kind, USUAL_WAY);
            raise(kind);
        }
    }

    pub fn watch_for_stop() {
        for kind in STOPS {
            unsafe { signal(kind, say_last_words as extern "C" fn(c_int) as usize) };
        }
    }

    pub fn enable_ansi() {}

    pub fn size() -> Option<(usize, usize)> {
        let request = TIOCGWINSZ?;
        let mut ws = WinSize::default();
        let ok = unsafe { ioctl(1, request, &raw mut ws) };
        (ok == 0 && ws.cols > 0 && ws.rows > 0).then_some((ws.cols as usize, ws.rows as usize))
    }
}

#[cfg(not(any(windows, unix)))]
mod imp {
    pub fn enable_ansi() {}

    pub fn watch_for_stop() {}

    pub fn size() -> Option<(usize, usize)> {
        None
    }
}
