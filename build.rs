fn main() {
    #[cfg(target_os = "windows")]
    {
        // 从 logo.svg 生成 icon.ico
        let ico_path = "assets/icon.ico";
        generate_ico_from_svg("assets/logo.svg", ico_path);

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path);
        res.set("ProductName", "Tao Player");
        res.set("FileDescription", "跨平台高性能多媒体播放器");
        res.compile().expect("编译 Windows 资源失败");
    }
}

#[cfg(target_os = "windows")]
fn generate_ico_from_svg(svg_path: &str, ico_path: &str) {
    println!("cargo::rerun-if-changed={svg_path}");

    let svg_data = std::fs::read(svg_path).expect("读取 SVG 文件失败");
    let tree = resvg::usvg::Tree::from_data(&svg_data, &resvg::usvg::Options::default())
        .expect("解析 SVG 失败");

    let sizes: &[u32] = &[256, 64, 48, 32, 16];
    let mut images: Vec<image::RgbaImage> = Vec::new();

    for &size in sizes {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("创建 Pixmap 失败");
        let sx = size as f32 / tree.size().width();
        let sy = size as f32 / tree.size().height();
        let scale = sx.min(sy);
        let dx = (size as f32 - tree.size().width() * scale) / 2.0;
        let dy = (size as f32 - tree.size().height() * scale) / 2.0;
        let transform =
            resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(dx, dy);
        resvg::render(&tree, transform, &mut pixmap.as_mut());
        let img = image::RgbaImage::from_raw(size, size, pixmap.data().to_vec())
            .expect("创建 RgbaImage 失败");
        images.push(img);
    }

    let file = std::fs::File::create(ico_path).expect("创建 ICO 文件失败");
    let encoder = image::codecs::ico::IcoEncoder::new(file);
    let frames: Vec<image::codecs::ico::IcoFrame<'_>> = images
        .iter()
        .map(|img| {
            image::codecs::ico::IcoFrame::as_png(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )
            .expect("创建 IcoFrame 失败")
        })
        .collect();
    encoder.encode_images(&frames).expect("编码 ICO 失败");
}
