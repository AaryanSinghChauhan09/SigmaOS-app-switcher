#![forbid(unsafe_code)]
fn main() {
    let wins = app_switcher::live_windows();
    let desks = app_switcher::live_desktops();
    println!("desktops={} windows={}", desks.len(), wins.len());
    for d in &desks {
        let n = wins.iter().filter(|w| w.desktop == d.index).count();
        println!(
            "  desktop {} {} [{} windows]{}",
            d.index,
            d.name,
            n,
            if d.current { " (current)" } else { "" }
        );
    }
    println!("--- switch order (top first) ---");
    for w in app_switcher::switch_order(&wins).iter().take(15) {
        println!(
            "  {:>12} d{} {}",
            format!("{:#x}", w.id),
            w.desktop,
            if w.title.len() > 60 {
                format!("{}…", &w.title[..57])
            } else {
                w.title.clone()
            }
        );
    }
}
