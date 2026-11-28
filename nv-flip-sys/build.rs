fn main() {
    cc::Build::new()
        .cpp(true)
        .files(["src/bindings.cpp"])
        .define("NOMINMAX", None)
        .flag_if_supported("-std=c++17")
        .flag_if_supported("/std:c++17")
        .flag_if_supported("/permissive-")
        .includes(["src/", "extern/src/cpp/", "extern/src/cpp/tool/"])
        .compile("flip");

    println!("cargo:rerun-if-changed=src/bindings.cpp");
    println!("cargo:rerun-if-changed=src/bindings.hpp");
    println!("cargo:rerun-if-changed=extern/src/cpp/FLIP.h");
    println!("cargo:rerun-if-changed=extern/src/cpp/tool/pooling.h");
}
