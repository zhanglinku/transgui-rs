fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=../../assets/app-icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/app-icon.ico");
        res.set("ProductName", "TransGUI RS");
        res.set("FileDescription", "TransGUI RS — Native Transmission Remote Client");
        res.compile().expect("failed to compile Windows icon resource");
    }
}