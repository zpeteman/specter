/// Returns the ASCII logo depending on the Windows version.
pub fn get_logo(os_version: &str) -> Vec<&'static str> {
    if os_version.contains("10") {
        // Windows 10 logo (neofetch style)
        vec![
            "        .==.",
            "       ()oo()-.",
            "    .==.======\\\\",
            "   ()oo()======|",
            "      '========'",
            "       ||    ||",
            "     ~~~~~~~-~~~",
        ]
    } else if os_version.contains("11") {
        // Windows 11 logo (neofetch style)
        vec![
            "        .==.",
            "       ()oo()-.",
            "    .==.======\\\\",
            "   ()oo()======|",
            "      '========'",
            "       || ## ||",
            "     ~~~~~~~-~~~",
        ]
    } else {
        // Default Specter logo
        vec![
            "    .-.",
            "   (o o) boo!",
            "   | O \\",
            "   \\   \\",
            "    `~~~'",
            "   SPECTER",
        ]
    }
}