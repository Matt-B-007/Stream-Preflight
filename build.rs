// Linux: builds the Kirigami window (QML module, Qt glue and resources).
// Windows: embeds the app icon in the .exe (shown in Explorer and the taskbar).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("linux") {
        linux_window();
        return;
    }
    if !target.contains("windows") {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icon/icon.ico");
    let rc = out.join("icon.rc");
    std::fs::write(
        &rc,
        format!(
            "1 ICON \"{}\"\n",
            ico.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    let obj = out.join("icon.o");
    let windres = if cfg!(windows) {
        "windres"
    } else {
        "x86_64-w64-mingw32-windres"
    };
    let ok = std::process::Command::new(windres)
        .arg(&rc)
        .arg("-O")
        .arg("coff")
        .arg("-o")
        .arg(&obj)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        println!("cargo:rustc-link-arg-bins={}", obj.display());
    } else {
        println!("cargo:warning=windres not found; the .exe will use the default icon");
    }
}

/// The QML files of the Linux window, in qml/.
const QML: &[&str] = &[
    "qml/Main.qml",
    "qml/Theme.qml",
    "qml/Store.qml",
    "qml/Rail.qml",
    "qml/Logo.qml",
    "qml/Chip.qml",
    "qml/IconButton.qml",
    "qml/Shell.qml",
    "qml/NextBar.qml",
    "qml/Toast.qml",
    "qml/RecordingRow.qml",
    "qml/OptionView.qml",
    "qml/ObsSketch.qml",
    "qml/PageHeader.qml",
    "qml/PreviewSheet.qml",
    "qml/PreflightExtras.qml",
    "qml/ReadingsStrip.qml",
    "qml/SketchCard.qml",
    "qml/TopBar.qml",
    "qml/Card.qml",
    "qml/HeroCard.qml",
    "qml/Pill.qml",
    "qml/Ring.qml",
    "qml/Tile.qml",
    "qml/MeterTile.qml",
    "qml/GlowButton.qml",
    "qml/SoftButton.qml",
    "qml/LinkButton.qml",
    "qml/CheckLine.qml",
    "qml/TickRow.qml",
    "qml/Sparkline.qml",
    "qml/Caps.qml",
    "qml/Body.qml",
    "qml/Banner.qml",
    "qml/StatGrid.qml",
    "qml/ModeTile.qml",
    "qml/Fold.qml",
    "qml/ScoreDial.qml",
    "qml/DeckPage.qml",
    "qml/TestPage.qml",
    "qml/FixesPage.qml",
    "qml/ReadyPage.qml",
    "qml/SetupPage.qml",
    "qml/LivePage.qml",
    "qml/HistoryPage.qml",
    "qml/SettingsPage.qml",
    "qml/HelpPage.qml",
    "qml/GetStartedPage.qml",
    "qml/Dialogs.qml",
];

fn linux_window() {
    use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};
    // Theme and Store are singletons: the colours, and the app's state.
    let files: Vec<QmlFile> = QML
        .iter()
        .map(|f| QmlFile::from(f).singleton(f.ends_with("/Theme.qml") || f.ends_with("/Store.qml")))
        .collect();
    CxxQtBuilder::new_qml_module(QmlModule::new("org.streampreflight.app").qml_files(files))
        .qt_module("Widgets")
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .qrc_resources([
            "assets/fonts/Inter-Regular.ttf",
            "assets/fonts/JetBrainsMono-Regular.ttf",
            "assets/fonts/SpaceGrotesk-SemiBold.ttf",
            "assets/icon/icon-256.png",
            "assets/icon/rail-deck.svg",
            "assets/icon/rail-test.svg",
            "assets/icon/rail-fixes.svg",
            "assets/icon/rail-live.svg",
            "assets/icon/rail-history.svg",
            "assets/icon/rail-setup.svg",
            "assets/icon/search.svg",
            "assets/icon/help.svg",
            "assets/icon/settings.svg",
        ])
        .files(["src/gui/mod.rs", "src/gui/bridge.rs"])
        .cpp_file("src/gui/app.cpp")
        .build();
}
