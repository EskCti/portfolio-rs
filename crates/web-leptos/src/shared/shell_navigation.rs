#[derive(Clone)]
pub struct NavItem {
    pub label: &'static str,
    pub href: &'static str,
}

pub fn main_nav_items() -> Vec<NavItem> {
    vec![
        NavItem {
            label: "Painel",
            href: "/sistema/painel",
        },
        NavItem {
            label: "Configurações",
            href: "/sistema/configuracoes",
        },
        NavItem {
            label: "Segurança",
            href: "/sistema/painel/security",
        },
        NavItem {
            label: "Banner",
            href: "/sistema/banner",
        },
        NavItem {
            label: "Sobre",
            href: "/sistema/sobre",
        },
        NavItem {
            label: "Serviços",
            href: "/sistema/servicos",
        },
        NavItem {
            label: "Trabalhos",
            href: "/sistema/trabalhos",
        },
        NavItem {
            label: "Equipe",
            href: "/sistema/equipe",
        },
    ]
}
