//! Energy's units (Benjamin, 29 Dec: "come up with a unit of measure (MW?)"). The simulation counts
//! energy in E; one E is four megajoules (data/economy.toml `per_mj` = 0.25 E a MJ, what fuel
//! burns to; the Helios flock's light and a rig's lift divide by 4e6 J too), so a flow of E a
//! second is 4 MW. Read as one MJ until 30 Dec, every figure on screen was a quarter of the
//! truth (the harvest agent found it). Stored energy reads in MJ, GJ or TJ, flows in kW, MW or
//! GW, whichever keeps the number short.

/// Megajoules in one E.
pub const MJ_PER_E: f64 = 4.0;

/// Energy (in E), short: 850 MJ, 16.4 GJ, 1.2 TJ.
pub fn energy(e: f64) -> String {
    let e = e * MJ_PER_E;
    let a = e.abs();
    if a >= 1e6 {
        format!("{:.1} TJ", e / 1e6)
    } else if a >= 1e4 {
        format!("{:.0} GJ", e / 1e3)
    } else if a >= 1e3 {
        format!("{:.1} GJ", e / 1e3)
    } else {
        format!("{e:.0} MJ")
    }
}

/// Power (in E a second), short, signed when asked: +12 MW, 850 kW, -1.4 GW.
pub fn power(p: f64, signed: bool) -> String {
    let p = p * MJ_PER_E;
    let a = p.abs();
    let s = if a >= 1e3 {
        format!("{:.1} GW", p / 1e3)
    } else if a >= 10.0 {
        format!("{p:.0} MW")
    } else if a >= 1.0 {
        format!("{p:.1} MW")
    } else {
        format!("{:.0} kW", p * 1e3)
    };
    if signed && p > 0.0 { format!("+{s}") } else { s }
}
