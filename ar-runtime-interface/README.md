# ar-runtime-interface
Runtime interface to communicate with extension

# Usage

On node
```toml
arweave-rust = { workspace = true, features = ["ar-runtime-interface", "ar-substrate", "ar-core"] }
[features]
std = [..., "arweave-rust/std"]
```

Add a host function
```rust
type ChainExecutor = WasmExecutor<(
    OTHER_HOST_FUNTIONS...,
    arweave_rust::ar_runtime_interface::arweave_extension::HostFunctions,
)>;
```

Add arweave signer in custom extensions
```rust
// read a secret and create signer_impl
let signer = arweave_rust::ar_core::sign::RSASigner::parse_jwt_path(arweave_config).unwrap();

let signer_impl = Arc::new(
    arweave_rust::ar_substrate::signer::ArweaveExtensionImpl {
        signer: signer.clone(),
        enabled: true.into(),
    },
)

// somewhere in offchain workers
let offchain_workers =
    sc_offchain::OffchainWorkers::new(sc_offchain::OffchainWorkerOptions {
        ...
        custom_extensions: move |_| vec![Box::new(
                arweave_rust::ar_substrate::extension::ArweaveSignerExt(signer_impl.clone()),
                ) as Box<_>],
    })?;
```

Now you can call in pallet offchain hook something like that
```toml
arweave-rust = { workspace = true, features = ["ar-runtime-interface", "ar-substrate", "ar-errors"] }
[features]
std = [..., "arweave-rust/std"]
```

```rust
if !arweave_rust::ar_runtime_interface::arweave_extension::enabled() {
    return;
}

let tx = ar_runtime_interface::arweave_extension::signed_transaction(
    data.to_vec(),
    fee_from_http_request,
    last_tx_from_http_request,
    vec![(
        "Content-Type".as_bytes().to_vec(),
        "application/json".as_bytes().to_vec(),
    )],
)
```