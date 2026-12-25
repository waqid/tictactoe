# Celebrations and About: design

Status: approved 2026-12-25

**Why:** make the small two-player game feel like a finished desktop app.

**Win:** the three winning marks pulse and confetti in the winner's color falls until the next click, which restarts as today. A draw has no confetti.

**About:** F1 toggles a panel over the board: name, version, "A two-player game", "By Waqid", "F1 to close". Esc or a click also closes it. That click never places a mark or restarts, and the game is kept. The title bar mentions F1.

**Constraints:** no new dependencies, no sound, single source file. Test the new logic. Correct the README's "under 100 lines" and "no text rendering" claims.

**Approaches**
- In-window panel with a tiny built-in pixel font: picked (font later replaced by smooth pre-rendered letters, because the pixel font looked rough); a real About screen, most code.
- One line in the title bar: least code, but cramped and easy to miss.
- GUI toolkit or font crate: too heavy for a one-dependency game.

**Left to the builder:** glyph shapes, animation timing, panel layout.
