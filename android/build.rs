//! Le son passe par une bibliotheque ecrite en C++ : on lui joint le necessaire du C++, lie en dur dans
//! l'application plutot que livre a cote.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-lib=static=c++_static");
        println!("cargo:rustc-link-lib=static=c++abi");
    }
}
