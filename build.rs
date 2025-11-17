fn main() {
    println!("cargo:rerun-if-changed=src/cpp/navic_core.cpp");
    println!("cargo:rerun-if-changed=src/cpp/navic_core.h");

    cc::Build::new()
        .cpp(true)
        .file("src/cpp/navic_core.cpp")
        .include("src/cpp")
        .flag_if_supported("-std=c++17")
        .compile("navic_core");
}
