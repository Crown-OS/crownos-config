crate::section! {
    pub struct Power in "power", keys PowerKey {
        pub screen_off_minutes as ScreenOffMinutes: u32 = 10,
        pub sleep_minutes as SleepMinutes: u32 = 30,
    }
}
