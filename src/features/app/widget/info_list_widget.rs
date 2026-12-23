use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{buffer::Buffer, layout::Rect, widgets::{Table, Widget}};

use crate::features::app::widget::{handle_key::HandleKey, info_widget_factory::InfoWidgetFactory, popup::Popup, table_widget::{TableWidget}};

pub struct InfoListWidget<'a, T, I> 
where
    T: Clone,
    for <'b> &'b I: Widget,
{
    table_widget: TableWidget<'a, T>,
    info_widget_factory: InfoWidgetFactory<T, I>,
    details_on: Option<T>,
}

impl<'a, T, I> InfoListWidget<'a, T, I> 
where
    T: Clone,
    for <'b> &'b I: Widget,
{
    pub fn new(title: &str, source: Vec<T>, table: Table<'a>, info_widget_factory: InfoWidgetFactory<T, I>) -> Self {
        let table_widget = TableWidget::new(title, source, table);
        Self {
            table_widget,
            info_widget_factory,
            details_on: None,
        }
    }
}

impl<T, I> InfoListWidget<'_, T, I> 
where
    T: Clone,
    for <'b> &'b I: Widget,
{
    fn open_details(&mut self) {
        self.details_on = self.table_widget.selected();
    }

    fn close_details(&mut self) {
        self.details_on = None;
    }

    fn handle_menu_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Up => self.table_widget.scroll_up(),
            KeyCode::Down => self.table_widget.scroll_down(),
            KeyCode::Enter => self.open_details(),
            _ => {},
        }
    }

    fn handle_info_key_event(&mut self, key_event: KeyEvent) {
        if key_event.code == KeyCode::Esc {
            self.close_details();
        }
    }
}

impl<T, I> HandleKey for InfoListWidget<'_, T, I> 
where
    T: Clone,
    for <'b> &'b I: Widget,
{
    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if self.details_on.is_some() {
            self.handle_info_key_event(key_event)
        } else {
            self.handle_menu_key_event(key_event)
        }
    }
}

impl<T, I> Widget for &mut InfoListWidget<'_, T, I> 
where
    T: Clone,
    for <'b> &'b I: Widget,
{
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.table_widget.render(area, buf);
        if let Some(target) = self.details_on.to_owned() {
            let info_widget = self.info_widget_factory.create(target);
            let popup = Popup::from_widget(info_widget);
            popup.render(area, buf);
        } 
    }
}
