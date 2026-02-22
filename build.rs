fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Tao Player");
        res.set("FileDescription", "跨平台高性能多媒体播放器");
        res.compile().expect("编译 Windows 资源失败");
    }
}
