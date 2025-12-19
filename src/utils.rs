use eframe::egui;

pub fn load_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let font_dir = std::path::PathBuf::from("C:\\Windows\\Fonts");
    let font_files = vec![
        "msyh.ttc",        // 微软雅黑
        "simhei.ttf",      // 黑体
        "simsun.ttc",      // 宋体
        "simkai.ttf",      // 楷体
    ];
    
    let mut font_loaded = false;
    for font_file in font_files {
        let mut font_path = font_dir.join(font_file);
        if !font_path.exists() {
            font_path = font_dir.join(font_file.to_uppercase());
        }
        if !font_path.exists() {
            font_path = font_dir.join(font_file.to_lowercase());
        }
        
        if font_path.exists() {
            if let Ok(font_data) = std::fs::read(&font_path) {
                let font_name = font_file.replace(".ttf", "").replace(".ttc", "");
                fonts.font_data.insert(
                    font_name.clone(),
                    std::sync::Arc::new(egui::FontData::from_owned(font_data)),
                );
                
                fonts.families.entry(egui::FontFamily::Proportional)
                    .or_insert_with(Vec::new)
                    .insert(0, font_name.clone());
                
                fonts.families.entry(egui::FontFamily::Monospace)
                    .or_insert_with(Vec::new)
                    .insert(0, font_name);
                
                font_loaded = true;
                break;
            }
        }
    }
    
    if font_loaded {
        ctx.set_fonts(fonts);
    }
}
