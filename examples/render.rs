//! Renders the toast and the list to BMP files, to look at the design outside the game.
fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output folder"));
    let mut p = achievements::state::Progress::from_text("1 100 5\n2 100 5\n3 100 5\n7 100 5\n13 27 0\n15 55 0\n34 74 0\n47 9 0\n50 100 6\n");
    p.apply(19, 100, 7);
    let icons = achievements::icons::load_all(&out.join("icons"));
    std::fs::write(out.join("toast.bmp"), achievements::draw::toast(49, icons[49].as_ref(), 1.0).to_bmp()).unwrap();
    std::fs::write(out.join("list1.bmp"), achievements::draw::list(&p, &icons, 0, 1.0).to_bmp()).unwrap();
    std::fs::write(out.join("list3.bmp"), achievements::draw::list(&p, &icons, 2, 1.0).to_bmp()).unwrap();
}
