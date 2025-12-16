use serde::{Serialize, Deserialize};


#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
        pub id: u32,
        pub content: String,
        pub done: bool,
    }

    impl Task {
        pub fn new (id: u32, content: String) -> Self {
            Task
            {
                id,
                content,
                done: false,
            }
        }
    }