use std::path::Path;
fn main() -> mochi_render::Result<()> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some("--render".as_ref()) {
        let path = args.next().ok_or("missing output file")?;
        let sheet = args.next().unwrap_or_else(|| "overview".into());
        return mochi_render::render_sheet(Path::new(&path), sheet.to_str().unwrap_or_default());
    }
    Ok(())
}
