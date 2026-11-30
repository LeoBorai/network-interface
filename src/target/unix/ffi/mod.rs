use libc::ifaddrs;

// Vendored patch vs network-interface 2.0.5: upstream implements `lladdr` in a C
// file compiled by a build script whose body is gated with
// `#[cfg(target_family = "unix")]`. That cfg is evaluated against the HOST when
// the script itself is compiled, so on Windows hosts the whole script body — and
// with it lladdr.o / libffi.a — silently disappears, and *-apple-darwin links
// fail with `undefined symbol: _lladdr`. Re-implementing the one-line helper in
// Rust removes the build script, cc-rs, and the host/target cfg hazard entirely.
//
// Equivalent of <net/if_dl.h>'s LLADDR(): the link-level address starts
// immediately after the sockaddr_dl fixed header (sdl_nlen name bytes).
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "tvos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "illumos",
))]
pub unsafe fn lladdr(ifap: *mut ifaddrs) -> *const u8 {
    const SDL_FIXED_HEADER_LEN: usize = 8; // s_len, s_family, sdl_index, sdl_type, sdl_nlen (packed struct prefix)
    let sdl = ifap as *const SockaddrDl;
    let nlen = unsafe { (*sdl).sdl_nlen } as usize;
    unsafe { (sdl as *const u8).add(SDL_FIXED_HEADER_LEN + nlen) }
}

/// Prefix layout of BSD's `struct sockaddr_dl` that we need (only up to sdl_nlen).
#[repr(C)]
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "tvos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "illumos",
))]
struct SockaddrDl {
    sdl_len: u8,
    sdl_family: u8,
    sdl_index: u16,
    sdl_type: u8,
    sdl_nlen: u8,
}
