#![cfg_attr(windows, windows_subsystem = "windows")]
mod platform;
use platform::Options;
use std::path::Path;

fn main() -> mochi_render::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        match arg.to_str().unwrap_or_default() {
            "--render" => {
                let path = args.next().ok_or("missing output file")?;
                let sheet = args.next().unwrap_or_else(|| "overview".into());
                return mochi_render::render_sheet(
                    Path::new(&path),
                    sheet.to_str().unwrap_or_default(),
                );
            }
            "--restore-cursor" => return platform::restore_cursor(),
            "--demo" => options.demo = true,
            "--roam" => options.roam = true,
            "--corgi" if options.demo => options.demo_pet = mochi_core::Pet::Corgi,
            "--seconds" => {
                let value = args.next().ok_or("missing number of seconds")?;
                options.seconds = Some(value.to_str().unwrap_or_default().parse()?);
            }
            other => return Err(format!("unknown option {other}").into()),
        }
    }
    platform::run(options)
}
