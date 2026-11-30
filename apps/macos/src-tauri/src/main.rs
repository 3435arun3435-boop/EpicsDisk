fn main() {
    let report = nexadesk_macos_client_lib::probe_macos_runtime_honesty();
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_default()
    );
}
