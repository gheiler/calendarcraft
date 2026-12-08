fn main() {
    // Only the Windows build embeds a version resource. The craft-app.json
    // release contract (craft-unofficial-launcher) reads ProductVersion from
    // the portable exe to confirm it installed the release it chose;
    // winresource takes the version from CARGO_PKG_VERSION.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set("FileDescription", "CalendarCraft")
            .set("ProductName", "CalendarCraft")
            .compile()
            .expect("windows version resource");
    }
}
