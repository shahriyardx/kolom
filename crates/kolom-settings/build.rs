use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let mut qml: Vec<String> = std::fs::read_dir("qml")
        .unwrap()
        .filter_map(|e| {
            let p = e.ok()?.path();
            (p.extension()? == "qml").then(|| p.to_string_lossy().into_owned())
        })
        .collect();
    qml.sort();
    let files = qml.iter().map(|f| QmlFile::from(f.as_str()).singleton(f.ends_with("/Theme.qml")));
    CxxQtBuilder::new_qml_module(QmlModule::new("app.kolom").qml_files(files))
        .qt_module("Quick")
        .files(["src/bridge.rs"])
        .build();
    println!("cargo::rerun-if-changed=qml");
}
