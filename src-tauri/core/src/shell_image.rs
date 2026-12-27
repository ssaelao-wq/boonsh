//! Windows' own pictures for a file as raw RGBA (what Explorer shows): the type icon, or the content thumbnail.
//! The Tauri app has its PNG data-URL twin in `shell_icons.rs`; the native window wants the pixels.

/// Straight (not premultiplied) RGBA from Windows' BGRA rows. No alpha anywhere = opaque; premultiplied pixels
/// (no colour above its alpha) are divided back.
pub fn to_rgba(bgra: &[u8]) -> Vec<u8> {
    let px = bgra.chunks_exact(4);
    let has_alpha = px.clone().any(|p| p[3] != 0);
    let premultiplied = has_alpha && px.clone().all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]);
    let mut out = Vec::with_capacity(bgra.len());
    for p in px {
        let a = if has_alpha { p[3] } else { 255 };
        let un = |c: u8| if premultiplied && a > 0 { ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8 } else { c };
        out.extend_from_slice(&[un(p[2]), un(p[1]), un(p[0]), a]);
    }
    out
}

/// (width, height, RGBA) of the file's type icon, `size` px square.
pub fn icon(path: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    imp::image(path, size, false)
}

/// (width, height, RGBA) of the content thumbnail, fitted in `size` px; None when Windows has none.
pub fn thumbnail(path: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    imp::image(path, size, true)
}

#[cfg(windows)]
mod imp {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SIIGBF_THUMBNAILONLY,
    };

    pub fn image(path: &str, size: u32, thumb: bool) -> Option<(u32, u32, Vec<u8>)> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); // per calling thread; S_FALSE the second time is fine
            let wide = HSTRING::from(path);
            let factory: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
            let flags = if thumb { SIIGBF_THUMBNAILONLY } else { SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK };
            let hbm = factory.GetImage(SIZE { cx: size as i32, cy: size as i32 }, flags).ok()?;
            let obj = HGDIOBJ(hbm.0);
            let mut bm = BITMAP::default();
            let ok = GetObjectW(obj, std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) != 0;
            let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
            let mut pixels = vec![0u8; (w.max(0) * h * 4) as usize];
            let mut got = 0;
            if ok && w > 0 && h > 0 {
                let mut info = BITMAPINFO::default();
                info.bmiHeader = BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down rows
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                };
                let dc = CreateCompatibleDC(None);
                got = GetDIBits(dc, hbm, 0, h as u32, Some(pixels.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
                let _ = DeleteDC(dc);
            }
            let _ = DeleteObject(obj);
            if got != h || got == 0 {
                return None;
            }
            Some((w as u32, h as u32, super::to_rgba(&pixels)))
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn image(_: &str, _: u32, _: bool) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}
