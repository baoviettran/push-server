fn main() {
    // Vendor protoc binary (no system protoc required)
    let (protoc_bin, _protoc_include) = protoc_prebuilt::init("29.5")
        .expect("failed to vendor protoc binary");
    // SAFETY: build.rs runs before any other threads exist, so modifying
    // environment variables is safe (no data races).
    unsafe { std::env::set_var("PROTOC", &protoc_bin) };

    // Compile .proto files with tonic service stubs
    tonic_prost_build::configure()
        .compile_protos(&["protos/push_server.proto"], &["protos"])
        .expect("failed to compile protos");

    // Re-run build.rs when proto files change
    println!("cargo:rerun-if-changed=protos/");
}
