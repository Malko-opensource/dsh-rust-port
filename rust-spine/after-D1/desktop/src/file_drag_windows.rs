use std::{
    mem::{forget, size_of},
    os::windows::ffi::OsStrExt,
    path::Path,
};
use windows::{
    core::{Error, Result, PCWSTR},
    Win32::{
        Foundation::{COLORREF, E_FAIL, HWND, POINT, SIZE},
        Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDIBits, GetObjectW,
            BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
        },
        System::{
            Com::{CoCreateInstance, IBindCtx, IDataObject, CLSCTX_INPROC_SERVER},
            Ole::{IDropSource, OleInitialize, OleUninitialize, DROPEFFECT_COPY},
        },
        UI::Shell::{
            BHID_DataObject, CLSID_DragDropHelper, IDragSourceHelper, IShellItem,
            IShellItemImageFactory, SHCreateItemFromParsingName, SHDoDragDrop, SHDRAGIMAGE,
            SIIGBF_ICONONLY,
        },
    },
};

struct Apartment;
impl Apartment {
    fn enter() -> Result<Self> {
        unsafe {
            OleInitialize(None)?;
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { OleUninitialize() };
    }
}

struct Bitmap(HBITMAP);
impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.0.into());
        }
    }
}

pub(crate) struct DragIcon {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

fn bitmap_info(width: i32, height: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn wide(file: &Path) -> Vec<u16> {
    file.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// Run Shell icon handlers on a worker; transfer only pixel data to the UI thread.
pub(crate) fn load_icon(file: &Path) -> Result<DragIcon> {
    let _apartment = Apartment::enter()?;
    let path = wide(file);
    unsafe {
        let item: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None::<&IBindCtx>)?;
        let bitmap = Bitmap(item.GetImage(SIZE { cx: 32, cy: 32 }, SIIGBF_ICONONLY)?);
        let mut description = BITMAP::default();
        if GetObjectW(
            bitmap.0.into(),
            size_of::<BITMAP>() as i32,
            Some((&raw mut description).cast()),
        ) == 0
        {
            return Err(Error::from_thread());
        }
        let (width, height) = (description.bmWidth, description.bmHeight);
        if !(1..=32).contains(&width) || !(1..=32).contains(&height) {
            return Err(E_FAIL.into());
        }
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return Err(Error::from_thread());
        }
        let copied = GetDIBits(
            dc,
            bitmap.0,
            0,
            height as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut bitmap_info(width, height),
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if copied != height {
            return Err(E_FAIL.into());
        }
        // Shell icons are premultiplied. The drag image manager multiplies the channels itself.
        for pixel in pixels.chunks_exact_mut(4) {
            let alpha = u16::from(pixel[3]);
            if alpha == 0 || alpha == 255 {
                continue;
            }
            for channel in &mut pixel[..3] {
                *channel = ((u16::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
        Ok(DragIcon {
            width,
            height,
            pixels,
        })
    }
}

impl DragIcon {
    fn attach(self, data: &IDataObject) -> Result<()> {
        unsafe {
            let helper: IDragSourceHelper =
                CoCreateInstance(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER)?;
            let mut bits = std::ptr::null_mut();
            let bitmap = Bitmap(CreateDIBSection(
                None,
                &bitmap_info(self.width, self.height),
                DIB_RGB_COLORS,
                &mut bits,
                None,
                0,
            )?);
            if bits.is_null() {
                return Err(E_FAIL.into());
            }
            std::ptr::copy_nonoverlapping(self.pixels.as_ptr(), bits.cast(), self.pixels.len());
            let image = SHDRAGIMAGE {
                sizeDragImage: SIZE {
                    cx: self.width,
                    cy: self.height,
                },
                ptOffset: POINT {
                    x: self.width / 2,
                    y: self.height / 2,
                },
                hbmpDragImage: bitmap.0,
                crColorKey: COLORREF(u32::MAX),
            };
            helper.InitializeFromBitmap(&image, data)?;
            // The drag image manager owns the HBITMAP on success.
            forget(bitmap);
            Ok(())
        }
    }
}

pub(crate) fn start(hwnd: HWND, file: &Path, icon: DragIcon) -> Result<()> {
    let _apartment = Apartment::enter()?;
    let path = wide(file);
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None::<&IBindCtx>)?;
        let data: IDataObject = item.BindToHandler(None::<&IBindCtx>, &BHID_DataObject)?;
        icon.attach(&data)?;
        SHDoDragDrop(Some(hwnd), &data, None::<&IDropSource>, DROPEFFECT_COPY)?;
    }
    Ok(())
}
