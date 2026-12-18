use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
};
pub fn cat(f: &mut Frame, head: Rect, cfg: &crate::config::Config) {
    let c = |k| cfg.color(k);
    fn put(f: &mut Frame, r: Rect, y: u16, line: Line) {
        f.render_widget(line, Rect::new(r.x, r.y + y, r.width, 1))
    }

    let fur = c("cat");
    put(f, head, 0, Line::styled("  ◢◣▄◢◣", fur));
    put(
        f,
        head,
        1,
        Line::from(vec![
            Span::styled(" ≡", fur),
            Span::styled(" •ω‹ ", Style::default().bg(fur).fg(c("ink")).bold()),
            Span::styled("≡", fur),
        ]),
    );
}
