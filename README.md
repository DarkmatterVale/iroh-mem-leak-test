# Memory Leak Test

To reproduce this:

1. Enter nix shell: `nix develop`
1. Build: `cargo build`
1. Run 1+ clients: `RUST_LOG=info NODE_NAME="client-1" target/debug/client`
1. Run 1 server: `RUST_LOG=info NODE_NAMES=<client #1 public key>,<client #2 public key>,... target/debug/server`

The client public keys are logged as info messages during startup of the clients. You can use your favorite memory profiler to view the memory consumption of the server, which will see increasing RSS.
