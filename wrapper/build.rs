fn main() {
    //todo: convert this to a for loop to add the logic to all cc and hh files automatically..
    println!("cargo:rerun-if-changed=cpp/gz.cc");
    println!("cargo:rerun-if-changed=cpp/gz.hh");

    cc::Build::new()
        .cpp(true)
        .file("cpp/gz.cc")
        .include("cpp")
        .flag("-std=c++17")
        .compile("gzbridge");
}
