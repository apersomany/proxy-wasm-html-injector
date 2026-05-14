# proxy-wasm-html-injector

A [Proxy-Wasm](https://github.com/proxy-wasm/spec) plugin written in Rust that injects HTML payloads into HTTP responses passing through Envoy.

## How It Works

1. Strips `accept-encoding` from upstream requests to ensure uncompressed responses.
2. On response, checks for `content-type: text/html`.
3. Appends the configured payload (e.g., a `<script>` tag) to the end of the response body when the full body has been received.

## Prerequisites

- [Rust](https://rustup.rs) toolchain
- `wasm32-wasip1` target: `rustup target add wasm32-wasip1`
- [Envoy](https://www.envoyproxy.io/) (with WASM/V8 runtime support)

## Build

```bash
cargo build --target wasm32-wasip1 --release
```

The compiled WASM binary is written to:
```
target/wasm32-wasip1/release/proxy_wasm_html_injector.wasm
```

## Run

```bash
envoy -c envoy.yaml
```

This starts Envoy on `0.0.0.0:10000`. Requests are proxied to `example.com` and the configured payload is appended to the end of the response body.

Test it:

```bash
curl -v http://localhost:10000/
```

## Configuration

The injected payload is set in `envoy.yaml` under the WASM filter's plugin configuration:

```yaml
vm_config:
  runtime: "envoy.wasm.runtime.v8"
  code:
    local:
      filename: target/wasm32-wasip1/release/proxy_wasm_html_injector.wasm
plugin_config:
  configuration:
    "@type": type.googleapis.com/google.protobuf.StringValue
    value: '<script>alert("hello world")</script>'
```

Change the `value` field to inject different content.

## License

MIT
