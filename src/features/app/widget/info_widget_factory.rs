use ratatui::widgets::Widget;

pub struct InfoWidgetFactory<T, I> 
where 
    T: Clone,
    for <'a> &'a I: Widget,
{
    create_fn: fn(T) -> I
}

impl<T, I> InfoWidgetFactory<T, I>
where 
    T: Clone,
    for <'a> &'a I: Widget,
{
    pub fn new(create_fn: fn(T) -> I) -> Self {
        Self { create_fn }
    }
}

impl<T, I> InfoWidgetFactory<T, I>
where
    T: Clone,
    for <'a> &'a I: Widget,
{
    pub fn create(&self, info: T) -> I {
        let factory = self.create_fn.to_owned();
        factory(info)
    }
}
