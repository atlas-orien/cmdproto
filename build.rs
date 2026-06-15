fn main() {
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
