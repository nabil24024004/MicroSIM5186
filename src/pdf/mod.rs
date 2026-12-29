use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

#[derive(Debug, Clone)]
pub struct RenderedPdfPage {
    pub doc_id: String,
    pub page_index: u32,
    pub page_count: u32,
    pub zoom_pct: u32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

enum PdfRequest {
    LoadAndRender {
        doc_id: String,
        bytes: Arc<Vec<u8>>,
        page_index: u32,
        zoom_pct: u32,
    },
    Shutdown,
}

#[derive(Debug)]
pub enum PdfResponse {
    Rendered(RenderedPdfPage),
    Error { doc_id: String, message: String },
}

pub struct PdfEngine {
    tx: Sender<PdfRequest>,
    rx: Receiver<PdfResponse>,
    pub page_counts: HashMap<String, u32>,
    pub cache: HashMap<(String, u32, u32), RenderedPdfPage>,
    pub pending: Option<(String, u32, u32)>,
    pub last_error: Option<String>,
}

impl Default for PdfEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfEngine {
    pub fn new() -> Self {
        let (req_tx, req_rx) = mpsc::channel::<PdfRequest>();
        let (res_tx, res_rx) = mpsc::channel::<PdfResponse>();

        thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            let mut docs: HashMap<String, PdfDocument> = HashMap::new();

            while let Ok(req) = req_rx.recv() {
                match req {
                    PdfRequest::Shutdown => break,
                    PdfRequest::LoadAndRender {
                        doc_id,
                        bytes,
                        page_index,
                        zoom_pct,
                    } => {
                        if !docs.contains_key(&doc_id) {
                            match load_pdf_doc_from_bytes(&bytes) {
                                Ok(doc) => {
                                    docs.insert(doc_id.clone(), doc);
                                }
                                Err(e) => {
                                    let _ = res_tx.send(PdfResponse::Error {
                                        doc_id,
                                        message: e,
                                    });
                                    continue;
                                }
                            }
                        }
                        if let Some(doc) = docs.get(&doc_id) {
                            match render_pdf_page(doc, &doc_id, page_index, zoom_pct) {
                                Ok(rendered) => {
                                    let _ = res_tx.send(PdfResponse::Rendered(rendered));
                                }
                                Err(e) => {
                                    let _ = res_tx.send(PdfResponse::Error {
                                        doc_id,
                                        message: e,
                                    });
                                }
                            }
                        }
                    }
                }
            }
            // Drop all WinRT PdfDocument COM objects before CoUninitialize
            docs.clear();
            unsafe {
                CoUninitialize();
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
            page_counts: HashMap::new(),
            cache: HashMap::new(),
            pending: None,
            last_error: None,
        }
    }

    pub fn poll(&mut self) -> Option<RenderedPdfPage> {
        let mut latest = None;
        while let Ok(msg) = self.rx.try_recv() {
            self.pending = None;
            match msg {
                PdfResponse::Rendered(page) => {
                    self.last_error = None;
                    self.page_counts.insert(page.doc_id.clone(), page.page_count);
                    self.cache.insert(
                        (page.doc_id.clone(), page.page_index, page.zoom_pct),
                        page.clone(),
                    );
                    latest = Some(page);
                }
                PdfResponse::Error { doc_id: _, message } => {
                    self.last_error = Some(message);
                }
            }
        }
        latest
    }

    pub fn request_page(
        &mut self,
        doc_id: &str,
        bytes: Arc<Vec<u8>>,
        page_index: u32,
        zoom_pct: u32,
    ) -> Option<&RenderedPdfPage> {
        let key = (doc_id.to_string(), page_index, zoom_pct);
        if self.cache.contains_key(&key) {
            return self.cache.get(&key);
        }
        if self.pending.as_ref() != Some(&key) {
            self.pending = Some(key);
            let _ = self.tx.send(PdfRequest::LoadAndRender {
                doc_id: doc_id.to_string(),
                bytes,
                page_index,
                zoom_pct,
            });
        }
        None
    }

    pub fn page_count(&self, doc_id: &str) -> Option<u32> {
        self.page_counts.get(doc_id).copied()
    }

    pub fn shutdown(&mut self) {
        let _ = self.tx.send(PdfRequest::Shutdown);
    }
}

impl Drop for PdfEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub fn load_pdf_doc_from_bytes(bytes: &[u8]) -> Result<PdfDocument, String> {
    let stream = InMemoryRandomAccessStream::new().map_err(|e| format!("Stream init: {}", e))?;
    let writer = DataWriter::CreateDataWriter(&stream).map_err(|e| format!("DataWriter: {}", e))?;
    writer
        .WriteBytes(bytes)
        .map_err(|e| format!("WriteBytes: {}", e))?;
    writer
        .StoreAsync()
        .map_err(|e| format!("StoreAsync: {}", e))?
        .get()
        .map_err(|e| format!("Store get: {}", e))?;
    writer
        .FlushAsync()
        .map_err(|e| format!("FlushAsync: {}", e))?
        .get()
        .map_err(|e| format!("Flush get: {}", e))?;
    writer
        .DetachStream()
        .map_err(|e| format!("DetachStream: {}", e))?;
    stream.Seek(0).map_err(|e| format!("Seek: {}", e))?;

    PdfDocument::LoadFromStreamAsync(&stream)
        .map_err(|e| format!("LoadFromStreamAsync: {}", e))?
        .get()
        .map_err(|e| format!("PdfDocument load error: {}", e))
}

pub fn render_pdf_page(
    doc: &PdfDocument,
    doc_id: &str,
    page_index: u32,
    zoom_pct: u32,
) -> Result<RenderedPdfPage, String> {
    let page_count = doc.PageCount().map_err(|e| format!("PageCount: {}", e))?;
    if page_count == 0 {
        return Err("PDF has 0 pages".into());
    }
    let idx = page_index.min(page_count - 1);
    let page = doc
        .GetPage(idx)
        .map_err(|e| format!("GetPage({}): {}", idx, e))?;

    let size = page.Size().map_err(|e| format!("Size: {}", e))?;
    let scale = (zoom_pct as f32 / 100.0).clamp(0.5, 3.0) * 1.45;
    let dst_w = (size.Width * scale).round().max(100.0) as u32;
    let dst_h = (size.Height * scale).round().max(100.0) as u32;

    let opts = PdfPageRenderOptions::new().map_err(|e| format!("RenderOpts: {}", e))?;
    opts.SetDestinationWidth(dst_w)
        .map_err(|e| format!("SetDestinationWidth: {}", e))?;
    opts.SetDestinationHeight(dst_h)
        .map_err(|e| format!("SetDestinationHeight: {}", e))?;

    let out_stream =
        InMemoryRandomAccessStream::new().map_err(|e| format!("OutStream: {}", e))?;
    page.RenderWithOptionsToStreamAsync(&out_stream, &opts)
        .map_err(|e| format!("RenderWithOptionsToStreamAsync: {}", e))?
        .get()
        .map_err(|e| format!("Render get: {}", e))?;

    let out_len = out_stream.Size().map_err(|e| format!("OutSize: {}", e))? as u32;
    out_stream.Seek(0).map_err(|e| format!("Seek out: {}", e))?;

    let reader = DataReader::CreateDataReader(&out_stream).map_err(|e| format!("Reader: {}", e))?;
    reader
        .LoadAsync(out_len)
        .map_err(|e| format!("LoadAsync: {}", e))?
        .get()
        .map_err(|e| format!("Load get: {}", e))?;

    let mut png_bytes = vec![0u8; out_len as usize];
    reader
        .ReadBytes(&mut png_bytes)
        .map_err(|e| format!("ReadBytes: {}", e))?;

    let img = image::load_from_memory(&png_bytes)
        .map_err(|e| format!("PNG decode: {}", e))?
        .to_rgba8();
    let (w, h) = img.dimensions();

    Ok(RenderedPdfPage {
        doc_id: doc_id.to_string(),
        page_index: idx,
        page_count,
        zoom_pct,
        width: w,
        height: h,
        rgba: img.into_raw(),
    })
}

/// Synchronous helper used in integration tests & diagnostics.
pub fn render_pdf_bytes_sync(pdf_bytes: &[u8], page_index: u32, zoom_pct: u32) -> Result<RenderedPdfPage, String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let doc = load_pdf_doc_from_bytes(pdf_bytes)?;
    render_pdf_page(&doc, "sync", page_index, zoom_pct)
}
