pub use imp::{enable_ansi, width};

#[cfg(windows)]
mod imp {
    use core::ffi::c_void;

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

    pub fn width() -> Option<usize> {
        let mut info = Info::default();
        let ok = unsafe { GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info) };
        let width = info.window.right - info.window.left + 1;
        (ok != 0 && width > 0).then_some(width as usize)
    }
}

#[cfg(unix)]
mod imp {
    use std::ffi::{c_int, c_ulong};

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
    }

    pub fn enable_ansi() {}

    pub fn width() -> Option<usize> {
        let request = TIOCGWINSZ?;
        let mut ws = WinSize::default();
        let ok = unsafe { ioctl(1, request, &raw mut ws) };
        (ok == 0 && ws.cols > 0).then_some(ws.cols as usize)
    }
}

#[cfg(not(any(windows, unix)))]
mod imp {
    pub fn enable_ansi() {}

    pub fn width() -> Option<usize> {
        None
    }
}
