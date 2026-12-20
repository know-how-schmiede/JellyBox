#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title {
    pub id: String,
    pub name: String,
    pub year: u16,
    pub minutes: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub name: String,
    pub titles: Vec<Title>,
}

pub fn demo_servers() -> Vec<Server> {
    vec![
        Server {
            name: "Demo-Mediathek".into(),
            titles: vec![
                Title {
                    id: "nordlicht".into(),
                    name: "Nordlicht".into(),
                    year: 2026,
                    minutes: 108,
                },
                Title {
                    id: "tiefblau".into(),
                    name: "Tiefblau".into(),
                    year: 2025,
                    minutes: 94,
                },
                Title {
                    id: "alpenflug".into(),
                    name: "Alpenflug".into(),
                    year: 2024,
                    minutes: 52,
                },
            ],
        },
        Server {
            name: "Leere Demo-Mediathek".into(),
            titles: vec![],
        },
    ]
}
