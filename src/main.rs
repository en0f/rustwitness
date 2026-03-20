fn main() {
    println!("rustwitness v{} ({}) [Wappalyzer rules: {}]",
        env!("CARGO_PKG_VERSION"), env!("GIT_SHA"), env!("WAPPALYZER_DATE"));
}
