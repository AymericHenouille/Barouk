use ratatui::{buffer::Buffer, layout::{Constraint, Flex, Layout, Rect}, widgets::{Clear, Widget}};

pub struct Popup<W>
where 
    for <'a> &'a W: Widget, 
{
    widget: W,
}

impl<W> Popup<W>
where 
    for <'a> &'a W: Widget,
{
    pub fn from_widget(widget: W) -> Self {
        Self { widget }
    }
}

impl<W> Widget for Popup<W>
where 
    for <'a> &'a W: Widget {
    
    fn render(self, area: Rect, buf: &mut Buffer) {
        let vertival = Layout::vertical([
            Constraint::Percentage(30)
        ]).flex(Flex::Center);
    
        let horizontal = Layout::horizontal([
            Constraint::Percentage(50)
        ]).flex(Flex::Center);

        let [area] = vertival.areas(area);
        let [area] = horizontal.areas(area);

        Clear.render(area, buf); 
        self.widget.render(area, buf);
    }
}
