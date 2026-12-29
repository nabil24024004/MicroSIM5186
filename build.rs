use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/micosim5186.ico");

    #[cfg(target_os = "windows")]
    {
        let ico_path = Path::new("assets/micosim5186.ico");
        if ico_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/micosim5186.ico");
            res.set("ProductName", "MicoSIM5186");
            res.set(
                "FileDescription",
                "Portable Official MIDAS MDA-8086 & MDA-8051 Microprocessor/Microcontroller Simulator",
            );
            res.set("CompanyName", "NeosparkX");
            res.set("LegalCopyright", "Copyright (c) NeosparkX");
            res.compile().expect("Failed to embed Windows icon & version resources");
        }
    }
}
