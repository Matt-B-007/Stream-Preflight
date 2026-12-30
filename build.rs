// Builds the window: the QML module, its Qt glue and resources.
fn main() {
    linux_window();
}

/// The QML files of the Linux window, in qml/.
const QML: &[&str] = &[
    "qml/Main.qml",
    "qml/Theme.qml",
    "qml/Store.qml",
    "qml/Rail.qml",
    "qml/Logo.qml",
    "qml/Chip.qml",
    "qml/Choice.qml",
    "qml/IconButton.qml",
    "qml/Shell.qml",
    "qml/Toast.qml",
    "qml/RecordingRow.qml",
    "qml/OptionView.qml",
    "qml/ObsSketch.qml",
    "qml/PageHeader.qml",
    "qml/PreviewSheet.qml",
    "qml/Divider.qml",
    "qml/PeerCard.qml",
    "qml/PulseDot.qml",
    "qml/PreflightExtras.qml",
    "qml/ReadingsStrip.qml",
    "qml/SketchCard.qml",
    "qml/TopBar.qml",
    "qml/Card.qml",
    "qml/HeroCard.qml",
    "qml/Pill.qml",
    "qml/AnswerCard.qml",
    "qml/CheckRow.qml",
    "qml/LiveStrip.qml",
    "qml/MeterTile.qml",
    "qml/GlowButton.qml",
    "qml/SoftButton.qml",
    "qml/LinkButton.qml",
    "qml/CheckLine.qml",
    "qml/TickBox.qml",
    "qml/TickRow.qml",
    "qml/Sparkline.qml",
    "qml/StepDot.qml",
    "qml/LastStreamCard.qml",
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
    "qml/DetailsPage.qml",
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
