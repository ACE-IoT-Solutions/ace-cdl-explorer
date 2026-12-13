use std::io::Read;
fn main() {
    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).unwrap();
    println!("{}", cdl_inspect::inspect_cxf_json(&source));
}
