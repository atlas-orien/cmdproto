fn main() {
    println!("cargo:rerun-if-changed=proto/packet.proto");
    println!("cargo:rerun-if-changed=proto/cmd.proto");
    println!("cargo:rerun-if-changed=proto/msg/msg_1001.proto");

    std::env::set_var("PROTOC", protobuf_src::protoc());

    prost_build::Config::new()
        .compile_protos(
            &[
                "proto/packet.proto",
                "proto/cmd.proto",
                "proto/msg/msg_1001.proto",
            ],
            &["proto/"],
        )
        .unwrap();
}
