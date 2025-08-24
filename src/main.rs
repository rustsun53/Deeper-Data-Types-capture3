fn main() {
    let nama1: &str = "Alice";                  // &str, string yang tidak bisa diubah
    let mut nama2: String = String::from("Bob"); // String yang bisa diubah

    println!("Nama1: {}", nama1);
    println!("Nama2 sebelum: {}", nama2);

    nama2.push_str("y"); // menambah huruf 'y' jadi "Boby"
    println!("Nama2 sesudah: {}", nama2);
}