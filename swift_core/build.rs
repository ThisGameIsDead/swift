// Sets VRL_BUILD_NUMBER so the ported logger can stamp a build id. Override
// from the environment when a release build pins a specific number.
fn main() {
    let build = std::env::var("VRL_BUILD_NUMBER").unwrap_or_else(|_| "0".to_string());
    println!("cargo:rustc-env=VRL_BUILD_NUMBER={build}");
    println!("cargo:rerun-if-env-changed=VRL_BUILD_NUMBER");
}
