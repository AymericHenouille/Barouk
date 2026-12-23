use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::{Line, Span}, widgets::{Block, BorderType, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Table, TableState, Widget}};

pub struct TableWidget<'a, T: Clone> {
    title: String,
    source: Vec<T>,
    table: Table<'a>,
    table_state: TableState,
    scrollbar_state: ScrollbarState,
}

impl<'a, T: Clone> TableWidget<'a, T> {
    pub fn new(title: &str, source: Vec<T>, table: Table<'a>) -> Self {
        let count = source.len();
        let selected = (count > 0).then_some(0);
        Self {
            title: title.to_owned(),
            source,
            table,
            table_state: TableState::default().with_selected(selected),
            scrollbar_state: ScrollbarState::default().position(0),
        }
    }

    pub fn selected(&self) -> Option<T> {
        self.table_state.selected()
            .and_then(|index| self.source.get(index))
            .cloned()
    }

    pub fn scroll_up(&mut self) {
        self.table_state.scroll_up_by(1);
        self.sync_scrollbar();
    }

    pub fn scroll_down(&mut self) {
        self.table_state.scroll_down_by(1);
        self.sync_scrollbar();
    }

    fn sync_scrollbar(&mut self) {
        let position = self.table_state.selected().unwrap_or(0);
        self.scrollbar_state = self.scrollbar_state
            .position(position);
    }
}

impl<T: Clone> TableWidget<'_, T> {
    pub fn create_block(&self) -> Block<'static> {
        let description_style = Style::new().bold();
        let key_style = Style::new().blue().italic();

        let title_description = Span::styled(self.title.clone(), description_style);
        let title_key = format!("({})", self.source.len());
        let title_key = Span::styled(title_key, key_style);
        let title_line = Line::from(vec![
            " ".into(),
            title_description,
            " ".into(),
            title_key,
            " ".into(),
        ]);

        let navigate_description = Span::styled("Navigate", description_style);
        let navigate_key = Span::styled("<UP> <DOWN>", key_style);
        let navigate_line = Line::from(vec![
            " ".into(),
            navigate_description,
            " ".into(),
            navigate_key,
            " ".into(),
        ]);

        let select_description = Span::styled("Select", description_style);
        let select_key = Span::styled("<ENTER>", key_style);
        let select_line = Line::from(vec![
            " ".into(),
            select_description,
            " ".into(),
            select_key,
            " ".into(),
        ]);
        
        let quit_description = Span::styled("Quit", description_style);
        let quit_key = Span::styled("<Q>", key_style);
        let quit_line = Line::from(vec![
            " ".into(),
            quit_description,
            " ".into(),
            quit_key,
            " ".into(),
        ]);

        Block::bordered()
            .title_top(title_line.centered())
            .title_bottom(navigate_line.centered())
            .title_bottom(select_line.centered())
            .title_bottom(quit_line.centered())
            .border_type(BorderType::Thick)
    }
}

impl<T: Clone> Widget for &mut TableWidget<'_, T> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = self.create_block();
        let table = self.table.clone().block(block);
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        
        StatefulWidget::render(table, area, buf, &mut self.table_state);
        StatefulWidget::render(scrollbar, area, buf, &mut self.scrollbar_state);
    }
}
