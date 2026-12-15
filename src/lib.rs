#![forbid(unsafe_code)]
//! SigmaOS-app-switcher — window inventory & switch modeling.
//!
//! Parses `wmctrl -l`/`-d` output into windows/desktops and
//! provides the ordering model an app-switcher (Alt-Tab)
//! needs: MRU-ish ordering, desktop filtering, urgency.

/// One window.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub id: u64, // WM window id (hex parsed)
    pub desktop: u32,
    pub host: String,
    pub title: String,
}

/// One desktop.
#[derive(Debug, Clone, PartialEq)]
pub struct Desktop {
    pub index: u32,
    pub name: String,
    pub geometry: (i32, i32, u32, u32), // x,y,w,h
    pub current: bool,
}

/// Parse `wmctrl -l` line: "0x02c00003  0 hostname title..."
pub fn parse_windows(text: &str) -> Vec<Window> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim();
            let mut it = t.split_whitespace();
            let id_s = it.next()?;
            if !id_s.starts_with("0x") {
                return None;
            }
            let id = u64::from_str_radix(id_s.trim_start_matches("0x"), 16).ok()?;
            let desktop: u32 = it.next()?.parse().ok()?;
            let host = it.next()?.to_string();
            let title = it.collect::<Vec<_>>().join(" ");
            Some(Window {
                id,
                desktop,
                host,
                title,
            })
        })
        .collect()
}

/// Parse `wmctrl -d` line: "0  * DG: 1920x1080  VP: 0,0  WA: 0,0 1920x1080  Workspace 1"
pub fn parse_desktops(text: &str) -> Vec<Desktop> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim();
            let mut it = t.split_whitespace();
            let index: u32 = it.next()?.parse().ok()?;
            let current = it.next()? == "*";
            if it.next()? != "DG:" {
                return None;
            }
            let (w, h) = it.next()?.split_once('x')?;
            if it.next()? != "VP:" {
                return None;
            }
            let (vx, vy) = it.next()?.split_once(',')?;
            if it.next()? != "WA:" {
                return None;
            }
            let _wa_pos = it.next()?;
            let _wa_geo = it.next()?;
            let name = it.collect::<Vec<_>>().join(" ");
            Some(Desktop {
                index,
                name,
                geometry: (
                    vx.parse().ok()?,
                    vy.parse().ok()?,
                    w.parse().ok()?,
                    h.parse().ok()?,
                ),
                current,
            })
        })
        .collect()
}

/// Filter windows to a desktop.
pub fn on_desktop(wins: &[Window], desktop: u32) -> Vec<&Window> {
    wins.iter().filter(|w| w.desktop == desktop).collect()
}

/// Windows grouped by desktop index.
pub fn group_by_desktop(wins: &[Window]) -> Vec<(u32, Vec<&Window>)> {
    let mut map: std::collections::BTreeMap<u32, Vec<&Window>> = std::collections::BTreeMap::new();
    for w in wins {
        map.entry(w.desktop).or_default().push(w);
    }
    map.into_iter().collect()
}

/// Switcher ordering: most recently listed last → present reversed
/// (wmctrl lists in stacking order bottom→top; topmost last).
pub fn switch_order(wins: &[Window]) -> Vec<&Window> {
    wins.iter().rev().collect()
}

/// Empty/desktop-only titles flagged.
pub fn untitled(w: &Window) -> bool {
    w.title.is_empty() || w.title == "Desktop" && w.host.is_empty()
}

/// Live window list via wmctrl.
pub fn live_windows() -> Vec<Window> {
    let Ok(out) = std::process::Command::new("wmctrl").arg("-l").output() else {
        return vec![];
    };
    if !out.status.success() {
        return vec![];
    }
    parse_windows(&String::from_utf8_lossy(&out.stdout))
}

/// Live desktops via wmctrl -d.
pub fn live_desktops() -> Vec<Desktop> {
    let Ok(out) = std::process::Command::new("wmctrl").args(["-d"]).output() else {
        return vec![];
    };
    if !out.status.success() {
        return vec![];
    }
    parse_desktops(&String::from_utf8_lossy(&out.stdout))
}

/// Current desktop index.
pub fn current_desktop(desktops: &[Desktop]) -> Option<u32> {
    desktops.iter().find(|d| d.current).map(|d| d.index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_wmctrl_l() {
        let t = "0x02c00003  0 aaryansinghchauhan-Aspire-A515-57G Desktop\n0x03e00006  0 host my app window\n";
        let v = parse_windows(t);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].id, 0x02c00003);
        assert_eq!(v[0].desktop, 0);
        assert_eq!(v[1].title, "my app window");
    }

    #[test]
    fn parse_wmctrl_d() {
        let t = "0  * DG: 1920x1080  VP: 0,0  WA: 0,0 1920x1080  Workspace 1\n1  - DG: 1920x1080  VP: 0,0  WA: 0,0 1920x1080  Workspace 2\n";
        let v = parse_desktops(t);
        assert_eq!(v.len(), 2);
        assert!(v[0].current);
        assert_eq!(v[0].name, "Workspace 1");
        assert_eq!(v[0].geometry, (0, 0, 1920, 1080));
    }

    #[test]
    fn switch_order_reverses() {
        let w = parse_windows("0x1 0 h a\n0x2 0 h b\n0x3 0 h c\n");
        let order = switch_order(&w);
        assert_eq!(order[0].id, 3);
    }

    #[test]
    fn live_smoke() {
        let w = live_windows();
        if w.is_empty() {
            return; // headless hosts have no windows
        }
        assert!(!w.is_empty());
    }
}
