//! Embeds the Kodevi icon and the Windows manifest (per-monitor DPI
//! awareness, modern controls) into kodevi.exe. Does nothing elsewhere.

fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/logo/kodevi.ico");
        res.set_manifest_file("kodevi.exe.manifest");
        res.set("ProductName", "Kodevi");
        res.set("FileDescription", "Kodevi");
        if let Err(error) = res.compile() {
            panic!("could not embed the Windows resources: {error}");
        }
    }
}
