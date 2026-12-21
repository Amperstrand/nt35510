//! The sample's screens on the host: each one drawn into a panel the size of
//! the real one, which fails on a pixel outside it (hil-screens' sink).

#[cfg(test)]
mod tests {
    use hil_screens::sink::PanelSink;
    use nt35510_stm32f469i_disco::screens;

    #[test]
    fn every_screen_fits_the_panel() {
        for s in screens::ALL {
            let mut panel = Box::new(PanelSink::new());
            screens::draw(&mut *panel, s);
            drop(panel);
        }
    }

    #[test]
    fn the_instructions_clear_the_strip() {
        // Five lines from 76, 26 apart, end at 76 + 5 * 26 = 206; the strip starts at 728.
        for s in screens::ALL {
            assert!(s.lines.len() <= 6, "{}: {} lines", s.title, s.lines.len());
            assert!(!s.footer.is_empty(), "{}: no footer", s.title);
        }
        assert!(screens::STRIP_TOP > 76 + 6 * 26);
    }

    #[test]
    fn the_readings_fit_under_the_instructions() {
        let mut panel = Box::new(PanelSink::new());
        screens::draw(&mut *panel, &screens::READS);
        screens::line(
            &mut *panel,
            160,
            format_args!("0xDA {:02X}    0xDB {:02X}    0xDC {:02X}", 0, 0x80, 0),
        );
        screens::value(&mut *panel, 190, "id_matches", 1);
        screens::draw(&mut *panel, &screens::SCAN_LINE);
        for _ in 0..3 {
            screens::value(&mut *panel, 160, "scan line", 799);
        }
        screens::draw(&mut *panel, &screens::BRIGHTNESS);
        screens::value(&mut *panel, 160, "set to", 255);
        screens::value(&mut *panel, 190, "read back", 127);
    }
}
