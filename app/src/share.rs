//! Hands files to the system's own share window. Nothing is uploaded here: the person picks the app.
use spareseat_engine::Result;
use std::path::PathBuf;
use tauri::WebviewWindow;

/// Where the button is, in the window's own points: x, y, width and height.
pub type Spot = [f64; 4];

/// False when this system has no share window.
#[cfg(windows)]
pub fn share(w: &WebviewWindow, title: String, files: Vec<PathBuf>, _: Spot) -> Result<bool> {
    use std::sync::Mutex;
    use windows_collections::IIterable;
    use windows::{
        ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager},
        Foundation::TypedEventHandler,
        Storage::{IStorageItem, StorageFile},
        Win32::UI::Shell::IDataTransferManagerInterop,
        core::{AgileReference, HSTRING, Interface, factory},
    };
    static LAST: Mutex<Option<i64>> = Mutex::new(None);
    let open = || -> windows::core::Result<Vec<AgileReference<IStorageItem>>> { files.iter().map(|f| StorageFile::GetFileFromPathAsync(&HSTRING::from(f.as_path()))?.join()?.cast().and_then(|i| AgileReference::new(&i))).collect() };
    let items = open().map_err(|e| failed(&e))?;
    let hwnd = w.hwnd().map_err(|e| failed(&e))?.0 as isize;
    on_main(w, move || {
        let hwnd = windows::Win32::Foundation::HWND(hwnd as *mut _);
        let show = || -> windows::core::Result<()> {
            let shell: IDataTransferManagerInterop = factory::<DataTransferManager, _>()?;
            // Safe: the window belongs to this app and this is its thread.
            let manager: DataTransferManager = unsafe { shell.GetForWindow(hwnd)? };
            let mut last = LAST.lock().unwrap();
            if let Some(t) = last.take() {
                let _ = manager.RemoveDataRequested(t);
            }
            *last = Some(manager.DataRequested(&TypedEventHandler::new(move |_, args: windows::core::Ref<DataRequestedEventArgs>| {
                let data = args.ok()?.Request()?.Data()?;
                data.Properties()?.SetTitle(&HSTRING::from(&title))?;
                let items = items.iter().map(|f| f.resolve().map(Some)).collect::<windows::core::Result<Vec<_>>>()?;
                data.SetStorageItemsReadOnly(&IIterable::from(items))
            }))?);
            drop(last);
            unsafe { shell.ShowShareUIForWindow(hwnd) }
        };
        show().map(|_| true).map_err(|e| failed(&e))
    })
}
#[cfg(target_os = "macos")]
pub fn share(w: &WebviewWindow, _: String, files: Vec<PathBuf>, [x, y, width, height]: Spot) -> Result<bool> {
    use objc2::{AnyThread, rc::Retained, runtime::AnyObject};
    use objc2_app_kit::{NSSharingServicePicker, NSView};
    use objc2_foundation::{NSArray, NSPoint, NSRect, NSRectEdge, NSSize, NSString, NSURL};
    let view = w.ns_view().map_err(|e| failed(&e))? as usize;
    on_main(w, move || {
        // Safe: the view lives as long as the window, and this is its thread.
        let view: &NSView = unsafe { &*(view as *const NSView) };
        let items: Vec<Retained<AnyObject>> = files.iter().map(|f| NSURL::fileURLWithPath(&NSString::from_str(&f.to_string_lossy())).into()).collect();
        let picker = unsafe { NSSharingServicePicker::initWithItems(NSSharingServicePicker::alloc(), &NSArray::from_retained_slice(&items)) };
        let flipped = view.isFlipped();
        let y = if flipped { y } else { view.bounds().size.height - y - height };
        picker.showRelativeToRect_ofView_preferredEdge(NSRect::new(NSPoint::new(x, y), NSSize::new(width, height)), view, if flipped { NSRectEdge::MaxY } else { NSRectEdge::MinY });
        Ok(true)
    })
}
#[cfg(target_os = "linux")]
pub fn share(_: &WebviewWindow, _: String, _: Vec<PathBuf>, _: Spot) -> Result<bool> {
    Ok(false)
}

#[cfg(not(target_os = "linux"))]
fn failed(e: &dyn std::fmt::Display) -> String {
    eprintln!("share: {e}");
    "unknown".into()
}
/// Share windows only open from the window's own thread.
#[cfg(not(target_os = "linux"))]
fn on_main(w: &WebviewWindow, f: impl FnOnce() -> Result<bool> + Send + 'static) -> Result<bool> {
    let (tx, rx) = std::sync::mpsc::channel();
    w.run_on_main_thread(move || drop(tx.send(f()))).map_err(|e| failed(&e))?;
    rx.recv().map_err(|e| failed(&e))?
}
