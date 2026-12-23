use crossterm::event::KeyEvent;

pub trait HandleKey {
    fn handle_key_event(&mut self, key: KeyEvent);
}
