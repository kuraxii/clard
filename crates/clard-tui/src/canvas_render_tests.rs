//! 渲染蓝图测试：用 TestBackend 渲染各页并输出 ASCII 蓝图（doc/03-ui设计.md 导出用）。
//!
//! 每个测试构造样本 APP → `Terminal::new(TestBackend::new(w,h))` → `Painter.draw` →
//! 读 buffer 逐格拼成文本。蓝图以 `println!` 输出，`cargo test -- --nocapture` 可见。

use ratatui::{Terminal, backend::TestBackend};

use clard_core::mihomo::models::{
    Connection, ConnectionMetaData, ConnectionType, DNSMode, DelayHistory, Groups, Network, ProviderType,
    Proxy as ProxyModel, ProxyType, Rule, RuleBehavior, RuleExtra, RuleFormat, RuleProvider, VehicleType,
};
use clard_proto::{AuditActor, AuditRecord, BackupItem, HelperConfig, ProfileItem, ProfileVersion, Settings};

use crate::app::{
    APP,
    logs::LogsTab,
    modal::{ChoiceListState, ChoicePurpose, ConfirmPurpose, ConfirmState, InputPurpose, InputState},
    page::Page,
    profiles::HistoryView,
    settings::SettingsTab,
    sysinfo::{NetIf, SysInfo},
};
use crate::canvas::Painter;

/// 渲染一页并返回 ASCII 蓝图（每行一个字符串，宽字符按 2 格处理）。
fn render(app: &APP, width: u16, height: u16) -> Vec<String> {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("terminal");
    let mut painter = Painter;
    painter.draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let w = width as usize;
    let mut lines = Vec::new();
    for row in buffer.content().chunks(w) {
        let mut s = String::new();
        let mut skip = 0usize;
        for c in row {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let sym = c.symbol();
            s.push_str(sym);
            skip = sym
                .chars()
                .next()
                .map(|ch| ch.len_utf16().saturating_sub(1))
                .unwrap_or(0);
        }
        lines.push(s);
    }
    lines
}

fn print_blueprint(title: &str, lines: &[String]) {
    println!("===== {title} =====");
    for (i, l) in lines.iter().enumerate() {
        println!("{:>3}|{}|", i, l);
    }
}

/// 构造一个样本 APP（各页填充示例数据）。
fn sample_app() -> APP {
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let backend = std::sync::Arc::new(
        clard_core::mihomo::backend::Backend::builder()
            .set_unix_socket("/tmp/clard-test.sock")
            .build()
            .expect("backend"),
    );
    let mut app = APP::init(tx, backend);

    // ---- Home ----
    app.home
        .apply_core_status("running".into(), Some(1623), Some("v1.18.0".into()), true);
    app.home.apply_helper_version("0.3.3".into());
    app.home.sysinfo = SysInfo {
        os: "Fedora Linux 44 (Workstation Edition)".into(),
        kernel: "6.14.0-300.fc44.x86_64".into(),
        cpu: "AMD Ryzen 7 5800X 8-Core Processor".into(),
        gpu: "NVIDIA GeForce RTX 3060".into(),
        mem_total_kib: 32 * 1024 * 1024,
        mem_available_kib: 18 * 1024 * 1024,
        nets: vec![
            NetIf {
                iface: "enp3s0".into(),
                gateway: "192.168.1.1".into(),
                dns: vec!["192.168.1.1".into()],
            },
            NetIf {
                iface: "wlp2s0".into(),
                gateway: "10.0.0.1".into(),
                dns: vec![],
            },
        ],
    };
    app.connections.update_traffic(clard_core::mihomo::models::Traffic {
        up: 2_048_000,
        down: 8_192_000,
    });
    app.connections
        .update_connections(clard_core::mihomo::models::Connections {
            download_total: 12_582_912_000,
            upload_total: 1_073_741_824,
            connections: Some(vec![]),
            memory: 96_468_992,
        });

    // ---- Profiles ----
    app.profiles.update_list(
        Some("R6aab5e0353d2".into()),
        vec![
            ProfileItem {
                uid: "R6aab5d0df5af".into(),
                name: "baipiaoyes".into(),
                url: "https://api.baipiaoyes.com/link/abc123?sub=3".into(),
                updated_at: Some(1_752_000_000),
                interval: 21_600,
                upload: 5_368_709_120,
                download: 20_132_659_200,
                total: 107_374_182_400,
                expire: Some(1_800_000_000),
                selected: vec![],
            },
            ProfileItem {
                uid: "R6aab5e0353d2".into(),
                name: "iKuuu_V2".into(),
                url: "https://api.sub-400.club/link/A2JDReDPX0nuFvib?sub=5".into(),
                updated_at: Some(1_752_000_000),
                interval: 0,
                upload: 0,
                download: 0,
                total: 0,
                expire: None,
                selected: vec![],
            },
        ],
    );

    // ---- Proxies ----
    let node_a = ProxyModel {
        all: None,
        expected_status: None,
        fixed: None,
        hidden: None,
        icon: None,
        now: None,
        test_url: None,
        id: None,
        provider_name: None,
        alive: true,
        history: vec![DelayHistory {
            time: "t".into(),
            delay: 120,
        }],
        extra: std::collections::HashMap::new(),
        name: "HK-01".into(),
        udp: true,
        uot: false,
        proxy_type: ProxyType::Shadowsocks,
        xudp: false,
        tfo: true,
        mptcp: false,
        smux: false,
        interface: String::new(),
        dialer_proxy: String::new(),
        routing_mark: 0,
    };
    let node_b = ProxyModel {
        all: None,
        expected_status: None,
        fixed: None,
        hidden: None,
        icon: None,
        now: None,
        test_url: None,
        id: None,
        provider_name: None,
        alive: false,
        history: vec![DelayHistory {
            time: "t".into(),
            delay: 0,
        }],
        extra: std::collections::HashMap::new(),
        name: "JP-01".into(),
        udp: true,
        uot: false,
        proxy_type: ProxyType::Vmess,
        xudp: false,
        tfo: false,
        mptcp: false,
        smux: false,
        interface: String::new(),
        dialer_proxy: String::new(),
        routing_mark: 0,
    };
    let group = ProxyModel {
        all: Some(vec!["HK-01".into(), "JP-01".into()]),
        expected_status: None,
        fixed: None,
        hidden: None,
        icon: None,
        now: Some("HK-01".into()),
        test_url: Some("https://www.gstatic.com/generate_204".into()),
        id: None,
        provider_name: Some("provider-a".into()),
        alive: true,
        history: vec![],
        extra: std::collections::HashMap::new(),
        name: "🚀 节点选择".into(),
        udp: true,
        uot: false,
        proxy_type: ProxyType::Selector,
        xudp: false,
        tfo: false,
        mptcp: false,
        smux: false,
        interface: String::new(),
        dialer_proxy: String::new(),
        routing_mark: 0,
    };
    app.proxies.update_groups(Groups {
        proxies: vec![node_a, node_b, group],
    });

    // ---- Connections ----
    let conn = Connection {
        id: "abc123".into(),
        metadata: ConnectionMetaData {
            network: Network::TCP,
            connection_type: ConnectionType::HTTP,
            source_ip: "192.168.1.100".into(),
            destination_ip: "142.250.72.14".into(),
            source_geo_ip: Some(vec!["CN".into()]),
            destination_geo_ip: Some(vec!["US".into()]),
            source_ip_asn: "AS4134".into(),
            destination_ip_asn: "AS15169".into(),
            source_port: "54321".into(),
            destination_port: "443".into(),
            inbound_ip: "127.0.0.1".into(),
            inbound_port: "7890".into(),
            inbound_name: "mixed".into(),
            inbound_user: String::new(),
            host: "www.google.com".into(),
            dns_mode: DNSMode::FakeIP,
            uid: 1000,
            process: "firefox".into(),
            process_path: "/usr/bin/firefox".into(),
            special_proxy: String::new(),
            special_rules: String::new(),
            remote_destination: String::new(),
            dscp: 0,
            sniff_host: String::new(),
        },
        upload: 12_582_912,
        download: 52_428_800,
        start: "2025-07-01 10:00:00".into(),
        chains: vec!["🚀 节点选择".into(), "HK-01".into()],
        rule: "GEOIP".into(),
        rule_payload: "CN".into(),
    };
    app.connections
        .update_connections(clard_core::mihomo::models::Connections {
            download_total: 12_582_912_000,
            upload_total: 1_073_741_824,
            connections: Some(vec![conn]),
            memory: 96_468_992,
        });

    // ---- Logs ----
    app.logs.set_app(
        0,
        vec![
            "10:00:01 [INFO]  [App]  profile updated".into(),
            "10:00:02 [WARN]  [App]  subscription empty, retry".into(),
        ],
    );
    app.logs.set_core(
        0,
        vec![
            "10:00:03 [INFO]  [Core]  mihomo started".into(),
            "10:00:04 [ERROR] [Core]  tun device failed".into(),
        ],
    );
    app.logs.set_audit(
        0,
        vec![
            AuditRecord {
                ts: 1_752_000_000_000,
                op: "tun.enable".into(),
                actor: AuditActor { uid: 1000, pid: 1234 },
                result: "ok".into(),
                op_id: "op-1".into(),
                phase: "result".into(),
                intent: "开启 TUN".into(),
                net: Some("clard0 link / tbl 2023 / rule 9100".into()),
                cfg_sha256: Some("aabbccddeeff00112233445566778899aabbccddeeff00112233445566778899".into()),
                err: None,
            },
            AuditRecord {
                ts: 1_752_000_000_000,
                op: "tun.enable".into(),
                actor: AuditActor { uid: 1000, pid: 1234 },
                result: "pending".into(),
                op_id: "op-1".into(),
                phase: "intent".into(),
                intent: "开启 TUN".into(),
                net: Some("clard0 link / tbl 2023 / rule 9100".into()),
                cfg_sha256: None,
                err: None,
            },
        ],
    );

    // ---- Settings ----
    app.settings.apply_settings(Settings::default());
    app.settings.apply_core_status(
        "running".into(),
        Some(1623),
        Some("v1.18.0".into()),
        Some("aabbccddeeff00112233445566778899aabbccddeeff00112233445566778899".into()),
    );
    app.settings.helper_version = Some("0.3.3".into());
    app.settings.apply_helper_config(HelperConfig::default());
    app.settings.apply_backups(vec![
        BackupItem {
            name: "backup-2025-07-01".into(),
            created_at: 1_752_000_000,
            size: 4_194_304,
        },
        BackupItem {
            name: "backup-2025-06-15".into(),
            created_at: 1_750_000_000,
            size: 8_388_608,
        },
    ]);

    // ---- Rules ----
    app.rules.update_rules(vec![
        Rule {
            index: 0,
            rule_type: "DOMAIN-SUFFIX".into(),
            payload: "google.com".into(),
            proxy: "🚀 节点选择".into(),
            size: 0,
            extra: Some(RuleExtra {
                disabled: false,
                hit_count: 128,
                hit_at: None,
                miss_count: 4,
                miss_at: None,
            }),
        },
        Rule {
            index: 1,
            rule_type: "GEOIP".into(),
            payload: "CN".into(),
            proxy: "DIRECT".into(),
            size: 0,
            extra: Some(RuleExtra {
                disabled: true,
                hit_count: 0,
                hit_at: None,
                miss_count: 0,
                miss_at: None,
            }),
        },
        Rule {
            index: 2,
            rule_type: "MATCH".into(),
            payload: String::new(),
            proxy: "🚀 节点选择".into(),
            size: 0,
            extra: None,
        },
    ]);
    let mut providers = std::collections::HashMap::new();
    providers.insert(
        "geosite-cn".into(),
        RuleProvider {
            behavior: RuleBehavior::Domain,
            format: RuleFormat::Yaml,
            name: "geosite-cn".into(),
            rule_count: 1234,
            provider_type: ProviderType::Rule,
            updated_at: "2025-07-01T10:00:00Z".into(),
            vehicle_type: VehicleType::HTTP,
        },
    );
    providers.insert(
        "geoip-cn".into(),
        RuleProvider {
            behavior: RuleBehavior::IpCidr,
            format: RuleFormat::Text,
            name: "geoip-cn".into(),
            rule_count: 5678,
            provider_type: ProviderType::Rule,
            updated_at: "2025-06-30T08:00:00Z".into(),
            vehicle_type: VehicleType::HTTP,
        },
    );
    app.rules.update_providers(providers);

    app
}

/// 渲染 Home 页蓝图。
#[test]
fn render_home_blueprint() {
    let mut app = sample_app();
    app.current_page = Page::Home;
    let lines = render(&app, 120, 40);
    print_blueprint("Home 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("Core / TUN")));
    assert!(lines.iter().any(|l| l.contains("System")));
    assert!(lines.iter().any(|l| l.contains("Traffic")));
    assert!(lines.iter().any(|l| l.contains("Service")));
}

/// 渲染 Profiles 页蓝图（选中第 2 个 profile，展示 current 标记与详情）。
#[test]
fn render_profiles_blueprint() {
    let mut app = sample_app();
    app.current_page = Page::Profiles;
    let lines = render(&app, 120, 40);
    print_blueprint("Profiles 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("Profiles (2)")));
    assert!(lines.iter().any(|l| l.contains("iKuuu_V2")));
    assert!(lines.iter().any(|l| l.contains("current")));
    assert!(lines.iter().any(|l| l.contains("Detail")));
}

/// 渲染 Proxies 页蓝图（宽屏三栏布局）。
#[test]
fn render_proxies_blueprint_wide() {
    let mut app = sample_app();
    app.current_page = Page::Proxies;
    let lines = render(&app, 140, 40);
    print_blueprint("Proxies 140x40 (3-col)", &lines);
    assert!(lines.iter().any(|l| l.contains("Groups")));
    assert!(lines.iter().any(|l| l.contains("Nodes")));
    assert!(lines.iter().any(|l| l.contains("Selection Detail")));
    assert!(lines.iter().any(|l| l.contains("HK-01")));
}

/// 渲染 Proxies 页蓝图（窄屏两栏+底部详情布局）。
#[test]
fn render_proxies_blueprint_narrow() {
    let mut app = sample_app();
    app.current_page = Page::Proxies;
    let lines = render(&app, 100, 40);
    print_blueprint("Proxies 100x40 (2-col+detail)", &lines);
    assert!(lines.iter().any(|l| l.contains("Groups")));
    assert!(lines.iter().any(|l| l.contains("Nodes")));
    assert!(lines.iter().any(|l| l.contains("Selection Detail")));
}

/// 渲染 Connections 页蓝图。
#[test]
fn render_connections_blueprint() {
    let mut app = sample_app();
    app.current_page = Page::Connections;
    let lines = render(&app, 140, 40);
    print_blueprint("Connections 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("Active")));
    assert!(lines.iter().any(|l| l.contains("Upload / s")));
    assert!(lines.iter().any(|l| l.contains("www.google.com")));
    assert!(lines.iter().any(|l| l.contains("Connection Detail")));
}

/// 渲染 Logs 页蓝图（App 栏）。
#[test]
fn render_logs_blueprint_app() {
    let mut app = sample_app();
    app.current_page = Page::Logs;
    app.logs.set_tab(LogsTab::App);
    let lines = render(&app, 140, 40);
    print_blueprint("Logs/App 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("profile updated")));
}

/// 渲染 Logs 页蓝图（Audit 栏，含配对行）。
#[test]
fn render_logs_blueprint_audit() {
    let mut app = sample_app();
    app.current_page = Page::Logs;
    app.logs.set_tab(LogsTab::Audit);
    let lines = render(&app, 140, 40);
    print_blueprint("Logs/Audit 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("tun.enable")));
    assert!(lines.iter().any(|l| l.contains("uid1000 pid1234")));
    assert!(lines.iter().any(|l| l.contains("ok")));
}

/// 渲染 Settings 页蓝图（General 页签）。
#[test]
fn render_settings_blueprint_general() {
    let mut app = sample_app();
    app.current_page = Page::Settings;
    app.settings.set_tab(SettingsTab::General);
    let lines = render(&app, 140, 40);
    print_blueprint("Settings/General 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("Mixed port")));
    assert!(lines.iter().any(|l| l.contains("[rule]")));
}

/// 渲染 Settings 页蓝图（TUN 页签）。
#[test]
fn render_settings_blueprint_tun() {
    let mut app = sample_app();
    app.current_page = Page::Settings;
    app.settings.set_tab(SettingsTab::Tun);
    let lines = render(&app, 140, 40);
    print_blueprint("Settings/TUN 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("TUN stack")));
    assert!(lines.iter().any(|l| l.contains("[gvisor]")));
}

/// 渲染 Settings 页蓝图（Backup 页签）。
#[test]
fn render_settings_blueprint_backup() {
    let mut app = sample_app();
    app.current_page = Page::Settings;
    app.settings.set_tab(SettingsTab::Backup);
    let lines = render(&app, 140, 40);
    print_blueprint("Settings/Backup 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("backup-2025-07-01")));
}

/// 渲染 Settings 页蓝图（About 页签）。
#[test]
fn render_settings_blueprint_about() {
    let mut app = sample_app();
    app.current_page = Page::Settings;
    app.settings.set_tab(SettingsTab::About);
    let lines = render(&app, 140, 40);
    print_blueprint("Settings/About 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("/var/clard/lib")));
}

/// 渲染 Rules 页蓝图（Rules 表）。
#[test]
fn render_rules_blueprint() {
    let mut app = sample_app();
    app.current_page = Page::Rules;
    let lines = render(&app, 140, 40);
    print_blueprint("Rules 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("DOMAIN-SUFFIX")));
    assert!(lines.iter().any(|l| l.contains("google.com")));
}

/// 渲染 Rules 页蓝图（Providers 表）。
#[test]
fn render_rules_blueprint_providers() {
    let mut app = sample_app();
    app.current_page = Page::Rules;
    app.rules.toggle_tab();
    let lines = render(&app, 140, 40);
    print_blueprint("Rules/Providers 140x40", &lines);
    assert!(lines.iter().any(|l| l.contains("geosite-cn")));
    assert!(lines.iter().any(|l| l.contains("IP-CIDR")));
}

/// 渲染输入弹窗蓝图。
#[test]
fn render_input_modal_blueprint() {
    let mut app = sample_app();
    app.input = Some(InputState::new("Import subscription", InputPurpose::ImportProfileUrl));
    if let Some(input) = &mut app.input {
        for ch in "https://example.com/sub".chars() {
            input.push_char(ch);
        }
    }
    let lines = render(&app, 120, 40);
    print_blueprint("Input modal 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("https://example.com/sub")));
}

/// 渲染确认弹窗蓝图。
#[test]
fn render_confirm_modal_blueprint() {
    let mut app = sample_app();
    app.confirm = Some(ConfirmState::new(
        "Delete profile",
        "Delete profile R6aab5e0353d2? This cannot be undone.",
        ConfirmPurpose::DeleteProfile {
            uid: "R6aab5e0353d2".into(),
        },
    ));
    let lines = render(&app, 120, 40);
    print_blueprint("Confirm modal 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("Delete profile R6aab5e0353d2?")));
}

/// 渲染选择列表弹窗蓝图。
#[test]
fn render_choice_modal_blueprint() {
    let mut app = sample_app();
    app.choice = Some(ChoiceListState::new(
        "Mode",
        vec!["rule".into(), "global".into(), "direct".into()],
        0,
        ChoicePurpose::SetMode,
    ));
    let lines = render(&app, 120, 40);
    print_blueprint("Choice modal 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("global")));
}

/// 渲染历史弹窗蓝图。
#[test]
fn render_history_modal_blueprint() {
    let mut app = sample_app();
    app.history = Some(HistoryView::new(
        "R6aab5e0353d2".into(),
        vec![
            ProfileVersion {
                version: 3,
                updated_at: Some(1_752_000_000),
            },
            ProfileVersion {
                version: 2,
                updated_at: Some(1_751_000_000),
            },
            ProfileVersion {
                version: 1,
                updated_at: Some(1_750_000_000),
            },
        ],
    ));
    let lines = render(&app, 120, 40);
    print_blueprint("History modal 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("v3")));
}

/// 渲染帮助弹窗蓝图。
#[test]
fn render_help_blueprint() {
    let mut app = sample_app();
    app.show_help = true;
    let lines = render(&app, 120, 40);
    print_blueprint("Help 120x40", &lines);
    assert!(lines.iter().any(|l| l.contains("Global")));
}

/// 渲染最小尺寸警告蓝图（<80x24）。
#[test]
fn render_minimum_size_blueprint() {
    let mut app = sample_app();
    let lines = render(&app, 60, 20);
    print_blueprint("Minimum size 60x20", &lines);
    assert!(lines.iter().any(|l| l.contains("Terminal too small")));
}
