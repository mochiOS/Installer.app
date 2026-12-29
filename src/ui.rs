use appcore::viewkit::theme::component_metrics::wizard as ui_size;
use appcore::viewkit::theme::SpacingTokens as UiSpacing;
use crate::backend::{BlockReason, PROVIDER_GAP};
use crate::controller::Controller;
use crate::model::{Action, Busy, Dialog as Modal, Page};
use mochios_device_consent::DataCategory;
use appcore::localization::Language;
use appcore::prelude::*;
use appcore::viewkit::{
    event::{EventContext, EventResult, ViewEvent},
    view::{Constraints, MeasureContext, PaintContext},
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct Cached {
    revision: u64,
    wide: bool,
    compact: bool,
    theme: Theme,
    view: Box<dyn View>,
}
pub struct InstallerView {
    core: Rc<Controller>,
    language: Language,
    cached: RefCell<Option<Cached>>,
    theme: Cell<Theme>,
}
impl InstallerView {
    pub fn new(core: Rc<Controller>, language: Language) -> Self {
        Self {
            core,
            language,
            cached: RefCell::new(None),
            theme: Cell::new(Theme::current()),
        }
    }
    fn page_title(&self, page: Page) -> &'static str {
        let japanese = match page {
            Page::Welcome => "ようこそ",
            Page::Terms => "利用規約",
            Page::Privacy => "プライバシーポリシー",
            Page::Licenses => "オープンソースライセンス",
            Page::Collection(DataCategory::UsageDiagnostics) => "使用状況と診断情報",
            Page::Collection(DataCategory::CrashReports) => "クラッシュレポート",
            Page::Collection(DataCategory::UpdateResults) => "アップデート結果",
            Page::ConsentSummary => "プライバシーと同意の確認",
            Page::Destination => "インストール先",
            Page::Storage => "ストレージの構成",
            Page::Review => "インストール内容の確認",
            Page::Installing => "インストール中",
            Page::Complete => "インストール完了",
        };
        self.language.text(page.title(), japanese)
    }

    fn disk_reason(&self, reason: &BlockReason) -> &'static str {
        match reason {
            BlockReason::System => self.language.text("Running system or installation media", "起動中のシステムまたはインストールメディアです。"),
            BlockReason::Mounted => self.language.text("A mounted volume is in use.", "マウント中のボリュームがあります。"),
            BlockReason::IncompleteInventory => self.language.text("Disk information is incomplete. Refresh the list.", "ディスク情報が不完全です。一覧を更新してください。"),
            BlockReason::UnknownSource => self.language.text("The installation source could not be identified.", "インストール元を特定できません。"),
            BlockReason::ReadOnly => self.language.text("Read-only disk", "読み取り専用のディスクです。"),
            BlockReason::UnknownAccess => self.language.text("Write access could not be verified.", "書き込みが可能か確認できません。"),
            BlockReason::UnknownCapacity => self.language.text("Disk capacity could not be verified.", "ディスクの容量を確認できません。"),
            BlockReason::UnsupportedSector => self.language.text("Requires 512-byte logical sectors.", "論理セクターが 512 バイトのディスクにのみ対応しています。"),
        }
    }

    fn policy_document_notice(&self) -> Text {
        self.metadata(self.language.text("Document language: Japanese", "文書の言語は日本語です"))
    }

    fn paragraph(text: impl Into<String>) -> Text {
        Text::body(text.into())
    }
    // Format only standalone headings in the bundled policy documents.
    // Preserve the original text for receipts and keep license bodies verbatim.
    fn policy_body(&self, page: Page, source: &str) -> VStack {
        let mut body = Self::stack();
        for (index, block) in source.split("\n\n").enumerate() {
            let block = block.trim_end_matches('\n');
            if block.is_empty() {
                continue;
            }
            if !block.contains('\n') {
                if let Some(title) = block.strip_prefix("# ") {
                    if index != 0 || title != self.page_title(page) {
                        body = body.child(Text::styled(title, TextRole::TitleMedium));
                    }
                    continue;
                }
                if let Some(title) = block.strip_prefix("## ") {
                    body = body.child(Text::styled(title, TextRole::TitleMedium));
                    continue;
                }
                if let Some(title) = block.strip_prefix("### ") {
                    body = body.child(Text::styled(title, TextRole::TitleSmall));
                    continue;
                }
            }
            body = body.child(Self::paragraph(block));
        }
        body
    }
    fn metadata(&self, text: impl Into<String>) -> Text {
        Text::metadata(text.into()).color(self.theme.get().colors.text_secondary)
    }
    fn stack() -> VStack {
        VStack::new()
            .alignment(StackAlignment::Stretch)
            .gap(StackGap::Medium)
    }
    fn heading(&self, title: &str, subtitle: &str) -> VStack {
        Self::stack()
            .child(Text::styled(title, TextRole::TitleLarge))
            .child(Self::paragraph(subtitle).color(self.theme.get().colors.text_secondary))
    }
    fn info(&self, title: &str, value: impl Into<String>) -> VStack {
        VStack::new()
            .alignment(StackAlignment::Stretch)
            .gap(StackGap::ExtraSmall)
            .child(Text::label(title))
            .child(self.metadata(value))
    }
    fn page(&self, compact: bool) -> Box<dyn View> {
        let model = self.core.model.borrow();
        let core = &self.core;
        let Some(docs) = model.documents.as_ref().ok() else {
            return Box::new(
                self.heading(
                    self.language.text("Installer resources are unavailable", "インストーラーの資料を利用できません"),
                    self.language.text("The required legal documents could not be loaded.", "必要な法的文書を読み込めませんでした。"),
                )
                .child(Self::paragraph(
                    model.documents.as_ref().unwrap_err().clone(),
                )),
            );
        };
        match model.page {
            Page::Welcome => {
                let mut content = Self::stack().gap(StackGap::Large);
                if let Some(icon) = &core.icon { content = content.child(Image::new(icon.clone()).accessibility_label(self.language.text("Installer", "インストーラー")).frame(self.theme.get().spacing.giant, self.theme.get().spacing.giant)); }
                Box::new(content.child(Text::styled("mochiOS Kinako", TextRole::DisplayMedium))
                    .child(self.metadata(format!("{} {}", self.language.text("Version", "バージョン"), model.release)))
                    .child(Self::paragraph(if model.installation_enabled {
                        self.language.text("Review the documents, then choose where to install mochiOS.", "利用条件とプライバシーポリシーを確認し、インストール先を選択してください。")
                    } else {
                        self.language.text("Preview only. You can review the terms and inspect disks. This build cannot install mochiOS.", "この版では利用条件とディスクの情報を確認できます。mochiOS のインストールはできません。")
                    })))
            }
            Page::Terms => Box::new(self.heading(self.language.text("Terms of Use", "利用規約"), self.language.text("Online service terms do not apply to a local installation.", "ローカルインストールにオンラインサービスの規約への同意は必要ありません。"))
                .child(self.metadata(format!("{} {}", self.language.text("Document version:", "文書の版"), docs.catalog.document_version)))
                .child(self.policy_document_notice())
                .child(self.policy_body(model.page, &docs.text("terms.txt")))),
            Page::Privacy => Box::new(self.heading(self.language.text("Privacy Policy", "プライバシーポリシー"), self.language.text("Usage statistics and automatic reporting are disabled.", "利用統計と診断情報の自動送信は停止中です。"))
                .child(self.metadata(format!("{} {}", self.language.text("Document version:", "文書の版"), docs.catalog.document_version)))
                .child(self.policy_document_notice())
                .child(self.policy_body(model.page, &docs.text("privacy.txt")))),
            Page::Licenses => {
                let mut names = List::new();
                for (index, license) in docs.catalog.licenses.iter().enumerate() {
                    let version = license.version.as_deref().unwrap_or(if license.name == "mochiOS" { &model.release } else { self.language.text("Version not specified", "バージョン未記載") });
                    names = names.row(core.row(&license.name, format!("{version} · {}", license.license), model.license == index, Action::License(index)));
                }
                let license = &docs.catalog.licenses[model.license];
                let detail = Self::stack().child(Text::styled(&license.name, TextRole::TitleMedium))
                    .child(self.metadata(&license.license))
                    .child(Text::label(self.language.text("Copyright", "著作権"))).child(Self::paragraph(docs.text(&license.copyright_file)))
                    .child(Text::label(self.language.text("License text", "ライセンス本文"))).child(Self::paragraph(docs.text(&license.body_file)));
                Box::new(self.heading(self.language.text("Open Source Licenses", "オープンソースライセンス"), self.language.text("Select software to read its copyright notice and license.", "ソフトウェアを選択すると、著作権表示とライセンスを確認できます。"))
                    .child(NavigationSplitView::new(
                        Scroll::new(core.license_list_scroll.clone()).content(names),
                        Scroll::new(core.license_detail_scrolls[model.license].clone()).content(ContentArea::pane(detail)))
                        .fixed_sidebar(ui_size::SIDEBAR).minimum_detail_width(0.0)
                        .sidebar_insets(appcore::viewkit::edge_insets::EdgeInsets::ZERO)
                        .layout().flex_grow(1.0)))
            }
            Page::Collection(category) => {
                let selected = model.drafts[category.index()];
                let theme = self.theme.get();
                let choice = |label: &str, allow: bool| {
                    let active = selected == Some(allow);
                    core.button(label, Action::Choose(allow))
                        .size(ButtonSize::Large)
                        .content(VStack::new().alignment(StackAlignment::Stretch).distribution(StackDistribution::Center)
                            .child(Text::body(label).alignment(TextAlignment::Center)
                                .color(if active { Color::WHITE } else { theme.colors.text_primary })))
                        .accessibility_label(label)
                        .accessibility_selected(active)
                        .style(if active { ButtonStyle::Primary } else { ButtonStyle::Standard })
                        .layout()
                        .frame(theme.spacing.giant * 3.0, theme.spacing.huge)
                };
                let choices: Box<dyn View> = if compact {
                    Box::new(VStack::new().gap(StackGap::Medium)
                        .child(choice(self.language.text("Agree", "同意する"), true))
                        .child(choice(self.language.text("Disagree", "同意しない"), false)))
                } else {
                    Box::new(HStack::new().gap(StackGap::Large)
                        .child(choice(self.language.text("Agree", "同意する"), true))
                        .child(choice(self.language.text("Disagree", "同意しない"), false)))
                };
                let mut content = VStack::new()
                    .alignment(StackAlignment::Stretch)
                    .gap(StackGap::ExtraLarge)
                    .child(VStack::new().alignment(StackAlignment::Stretch).gap(StackGap::Medium)
                        .child(Text::styled(self.page_title(model.page), TextRole::TitleLarge).alignment(TextAlignment::Center))
                        .child(Text::body(docs.text(&docs.disclosure(category, "en").summary_file))
                            .alignment(TextAlignment::Center).color(theme.colors.text_secondary))
                        .child(self.metadata(self.language.text("Document language: English", "文書の言語は英語です")).alignment(TextAlignment::Center)))
                    .child(HStack::new().child(Spacer::new()).child(choices).child(Spacer::new()))
                    .child(HStack::new().child(Spacer::new())
                        .child(core.button(if model.details[category.index()] { self.language.text("Hide Details", "詳細を隠す") } else { self.language.text("Show Details", "詳細を表示") }, Action::Details).toolbar())
                        .child(Spacer::new()));
                if model.details[category.index()] {
                    for field in &docs.disclosure(category, "en").fields {
                        content = content.child(self.info(&field.title, docs.text(&field.file)));
                    }
                }
                Box::new(content)
            }
            Page::ConsentSummary => {
                let mut content = self.heading(self.language.text("Privacy & Consent", "プライバシーと同意"), self.language.text("Review your choices before viewing disk information.", "ディスク情報を表示する前に、確認内容を見直してください。"));
                for (title, value, page) in [
                    (self.language.text("Terms of Use", "利用規約"), if model.record.terms.is_some() { self.language.text("Reviewed", "確認済み") } else { self.language.text("Not reviewed", "未確認") }, Page::Terms),
                    (self.language.text("Privacy Policy", "プライバシーポリシー"), if model.record.privacy.is_some() { self.language.text("Reviewed", "確認済み") } else { self.language.text("Not reviewed", "未確認") }, Page::Privacy),
                    (self.language.text("Open Source Licenses", "オープンソースライセンス"), if model.record.open_source_licenses.is_some() { self.language.text("Reviewed", "確認済み") } else { self.language.text("Not reviewed", "未確認") }, Page::Licenses),
                ] { content = content.child(self.summary_row(core, title, value, page)); }
                for category in DataCategory::ALL.into_iter().filter(|_| mochios_device_consent::REPORTING_ENABLED) {
                    content = content.child(self.summary_row(core, self.page_title(Page::Collection(category)), model.record.permission(category).map_or(self.language.text("Not selected", "未選択"), |p| if p.agreed() { self.language.text("Agree", "同意する") } else { self.language.text("Disagree", "同意しない") }), Page::Collection(category)));
                }
                Box::new(content)
            }
            Page::Destination => {
                let mut content = if model.installation_enabled {
                    self.heading(self.language.text("Choose a Destination", "インストール先を選択"), self.language.text("Select a disk for mochiOS. The running system and installation media cannot be used.", "インストール先を選択してください。起動中のディスクは選択できません。"))
                } else {
                    self.heading(self.language.text("Disk Information", "ディスク情報"), self.language.text("Preview only. No disks will be changed.", "確認のみのため、ディスクには書き込みません。"))
                }
                    .child(core.button(self.language.text("Refresh Disks", "ディスク一覧を更新"), Action::Refresh).toolbar().enabled(model.busy.is_none()));
                if let Some(inventory) = &model.inventory {
                    if inventory.disks.is_empty() {
                        content = content.child(Self::paragraph(if inventory.snapshot.physical_inventory_unavailable {
                            self.disk_reason(&BlockReason::IncompleteInventory)
                        } else {
                            self.language.text("No physical disks were found.", "物理ディスクが見つかりません。")
                        }));
                    }
                    for disk in &inventory.disks {
                        let capacity = if disk.entry.capacity == 0 {
                            self.language.text("Capacity unknown", "容量不明").to_owned()
                        } else {
                            bytes(disk.entry.capacity)
                        };
                        if model.installation_enabled && disk.blocked.is_none() {
                            let selected = model.selected_disk == Some(disk.entry.id);
                            content = content.child(core.button(&disk.entry.name, Action::SelectDisk(disk.entry.id))
                                .accessibility_selected(selected)
                                .style(if selected { ButtonStyle::Primary } else { ButtonStyle::Standard }));
                        } else {
                            content = content.child(Text::styled(&disk.entry.name, TextRole::TitleSmall));
                        }
                        content = content.child(self.metadata(match self.language {
                            Language::English => format!("{} · {}-byte sectors", capacity, disk.entry.sector_bytes),
                            Language::Japanese => format!("{} · セクター {} バイト", capacity, disk.entry.sector_bytes),
                        }));
                        if let Some(reason) = &disk.blocked {
                            content = content.child(Self::paragraph(self.disk_reason(reason)));
                        }
                    }
                } else if model.busy == Some(Busy::Discovering) { content = content.child(Self::paragraph(self.language.text("Reading disk information…", "ディスク情報を読み込み中…"))); }
                Box::new(content)
            }
            Page::Storage => {
                let mut content = self.heading(self.language.text("Storage Configuration", "ストレージの構成"), self.language.text("Review the destination and storage layout.", "インストール先とパーティションの構成を確認してください。"));
                if let Some(disk) = model.target() { content = content.child(self.info(self.language.text("Destination", "インストール先"), format!("{} · {}", disk.entry.name, bytes(disk.entry.capacity)))); }
                if let Some(plan) = &model.plan {
                    for partition in &plan.partitions { content = content.child(Self::paragraph(partition)); }
                } else if model.busy == Some(Busy::Preparing) {
                    content = content.child(Self::paragraph(model.progress.as_ref().map_or(self.language.text("Checking storage configuration…", "ストレージの構成を確認中…"), |progress| progress.stage.as_str())));
                } else {
                    content = content.child(self.metadata(self.language.text("A proposed partition layout has not been provided.", "パーティション構成の案がまだありません。")));
                    if let Some(inventory) = &model.inventory {
                        for part in inventory.snapshot.entries.iter().filter(|e| e.parent == model.selected_disk) {
                            content = content.child(self.info(if part.kind == appcore::storage::Kind::OutsidePartitions { self.language.text("Outside partitions", "パーティション外の領域") } else { self.language.text("Existing partition", "既存のパーティション") }, format!("{} · {}", part.name, bytes(part.capacity))));
                        }
                    }
                }
                Box::new(content)
            }
            Page::Review => {
                let mut content = self.heading(self.language.text("Review Installation", "インストール内容の確認"), self.language.text("Review every change before starting installation.", "インストールを開始する前に、変更内容をすべて確認してください。"))
                    .child(self.info(self.language.text("System", "システム"), format!("mochiOS Kinako {}", model.release)));
                if let Some(disk) = model.target() { content = content.child(self.info(self.language.text("Destination", "インストール先"), format!("{} · {} · ID {}", disk.entry.name, bytes(disk.entry.capacity), disk.entry.id))); }
                if let Some(plan) = &model.plan {
                    content = content.child(self.info(self.language.text("Partition layout", "パーティションの構成"), plan.partitions.join("\n")))
                        .child(self.info(self.language.text("Volumes to format", "フォーマットするボリューム"), plan.formats.join("\n")))
                        .child(self.info(self.language.text("Data to be removed", "削除されるデータ"), &plan.erased_data))
                        .child(self.info(self.language.text("Installation steps", "インストールの手順"), plan.steps.join("\n")));
                } else { content = content.child(Self::paragraph(self.language.text(
                    PROVIDER_GAP, "この環境では実際にディスクへ書き込むインストールを利用できません。",
                ))); }
                Box::new(content)
            }
            Page::Installing => {
                let mut content = self.heading(if model.error.is_some() { self.language.text("Installation Failed", "インストールに失敗しました") } else { self.language.text("Installing mochiOS", "mochiOS をインストール中") }, self.language.text("Keep your device powered on until installation finishes.", "インストールが完了するまでデバイスの電源を切らないでください。"));
                if let Some(progress) = &model.progress {
                    content = content.child(Self::paragraph(&progress.stage));
                    if let (Some(done), Some(total)) = (progress.completed, progress.total) {
                        if total > 0 && done <= total { content = content.child(ProgressBar::new(done as f32 / total as f32).accessibility_label(self.language.text("Installation progress", "インストールの進捗")))
                            .child(self.metadata(match self.language {
                                Language::English => format!("{} of {}", bytes(done), bytes(total)),
                                Language::Japanese => format!("{} / {}", bytes(done), bytes(total)),
                            })); }
                    }
                }
                if model.error.is_some() && model.busy.is_none() { content = content.child(core.button(self.language.text("Choose a Destination", "インストール先を選択"), Action::Recover)); }
                Box::new(content)
            }
            Page::Complete => Box::new(self.heading(self.language.text("Installation Complete", "インストール完了"), self.language.text("mochiOS Kinako is ready to use.", "mochiOS Kinako を使う準備ができました。"))
                .child(Self::paragraph(self.language.text("Disconnect any installation media before starting from your mochiOS disk.", "mochiOS のディスクから起動する前に、インストールメディアを取り外してください。")))
                .child(self.metadata(if core.supports_reboot() { self.language.text("Restart to begin using mochiOS.", "再起動して mochiOS を使い始めてください。") } else { self.language.text("Restart is unavailable in this environment.", "この環境では再起動できません。") }))
                .child(core.button(self.language.text("Restart", "再起動"), Action::Reboot).style(ButtonStyle::Primary).enabled(model.installed.is_some() && core.supports_reboot() && model.busy.is_none()))),
        }
    }
    fn summary_row(&self, core: &Controller, title: &str, value: &str, page: Page) -> HStack {
        let action = if matches!(page, Page::Collection(_)) {
            self.language.text("Change…", "変更…")
        } else {
            self.language.text("Read", "読む")
        };
        HStack::new()
            .alignment(StackAlignment::Center)
            .gap(StackGap::Medium)
            .child(self.info(title, value).layout().flex_grow(1.0))
            .child(core.button(action, Action::Edit(page)).toolbar())
    }
    fn sidebar(&self) -> VStack {
        let model = self.core.model.borrow();
        let mut sidebar = Self::stack()
            .gap(StackGap::Small)
            .child(Text::label(if model.installation_enabled {
                self.language.text("Install mochiOS", "mochiOS のインストール")
            } else {
                self.language.text("Installer Preview", "インストーラーのプレビュー")
            }));
        for (index, page) in Page::ALL.into_iter().filter(|p| {
            (model.installation_enabled || p.index() <= Page::Destination.index())
                && (mochios_device_consent::REPORTING_ENABLED || !matches!(p, Page::Collection(_)))
        }).enumerate() {
            sidebar = sidebar.child(
                Text::metadata(format!("{:02}  {}", index + 1, if page == Page::Destination && !model.installation_enabled {
                    self.language.text("Disk Information", "ディスク情報")
                } else { self.page_title(page) }))
                    .weight(if page == model.page { 600 } else { 400 })
                    .color(if page == model.page {
                        self.theme.get().colors.accent
                    } else {
                        self.theme.get().colors.text_secondary
                    }),
            );
        }
        sidebar
    }
    fn footer(&self) -> HStack {
        let model = self.core.model.borrow();
        let core = &self.core;
        let mut footer = HStack::new()
            .alignment(StackAlignment::Center)
            .gap(StackGap::Small);
        if model.page != Page::Welcome && !matches!(model.page, Page::Installing | Page::Complete) {
            footer = footer.child(
                core.button(
                    if model.editing {
                        self.language.text("Cancel Changes", "変更を取り消す")
                    } else {
                        self.language.text("Back", "戻る")
                    },
                    Action::Back,
                )
                .enabled(model.busy.is_none()),
            );
        }
        footer = footer.child(Spacer::new());
        match model.page {
            Page::Welcome => footer.child(
                core.button(self.language.text("Get Started", "はじめる"), Action::Next)
                    .style(ButtonStyle::Primary)
                    .enabled(model.can_next()),
            ),
            Page::Terms => footer
                .child(
                    core.button(self.language.text("Quit", "終了"), Action::DisagreeTerms)
                        .enabled(model.documents.is_ok()),
                )
                .child(
                    core.button(self.language.text("Continue", "続ける"), Action::AgreeTerms)
                        .style(ButtonStyle::Primary)
                        .enabled(model.documents.is_ok()),
                ),
            Page::Privacy => footer.child(
                core.button(self.language.text("Continue", "続ける"), Action::ConfirmPrivacy)
                    .style(ButtonStyle::Primary)
                    .enabled(model.documents.is_ok()),
            ),
            Page::Licenses => footer.child(
                core.button(self.language.text("Continue", "続ける"), Action::ConfirmLicenses)
                    .style(ButtonStyle::Primary)
                    .enabled(model.documents.is_ok()),
            ),
            Page::Review => footer.child(
                core.button(self.language.text("Install…", "インストール…"), Action::RequestInstall)
                    .style(ButtonStyle::Primary)
                    .enabled(model.plan.is_some() && model.consent_ready() && model.busy.is_none()),
            ),
            Page::ConsentSummary if !model.installation_enabled => footer.child(
                core.button(self.language.text("View Disks", "ディスク情報を表示"), Action::Next)
                    .style(ButtonStyle::Primary)
                    .enabled(model.can_next()),
            ),
            Page::Destination if !model.installation_enabled => footer.child(
                core.button(self.language.text("Close", "閉じる"), Action::Quit)
                    .style(ButtonStyle::Primary)
                    .enabled(model.busy.is_none()),
            ),
            Page::Installing | Page::Complete => footer,
            _ => footer.child(
                core.button(self.language.text("Continue", "続ける"), Action::Next)
                    .style(ButtonStyle::Primary)
                    .enabled(model.can_next()),
            ),
        }
    }
    fn responsive_footer(&self, compact: bool) -> Box<dyn View> {
        let model = self.core.model.borrow();
        if compact && model.page == Page::Terms {
            let back = self.core.button(
                if model.editing {
                    self.language.text("Cancel Changes", "変更を取り消す")
                } else {
                    self.language.text("Back", "戻る")
                },
                Action::Back,
            );
            Box::new(
                Self::stack()
                    .gap(StackGap::Small)
                    .child(
                        HStack::new()
                            .child(back)
                            .child(Spacer::new())
                            .child(self.core.button(self.language.text("Quit", "終了"), Action::DisagreeTerms)),
                    )
                    .child(
                        HStack::new().child(Spacer::new()).child(
                            self.core
                                .button(self.language.text("Continue", "続ける"), Action::AgreeTerms)
                                .style(ButtonStyle::Primary)
                                .enabled(model.documents.is_ok()),
                        ),
                    ),
            )
        } else {
            drop(model);
            Box::new(self.footer())
        }
    }
    fn root(&self, wide: bool, compact: bool) -> Box<dyn View> {
        let model = self.core.model.borrow();
        let page = model.page;
        let error = model.error.clone();
        drop(model);
        let collection = matches!(page, Page::Collection(_));
        let mut detail = Self::stack().distribution(if collection { StackDistribution::Center } else { StackDistribution::Start }).child(
            self.page(compact)
                .layout()
                .flex_grow(f32::from(page == Page::Licenses)),
        );
        if let Some(error) = error {
            detail =
                detail.child(Self::paragraph(error).color(self.theme.get().colors.destructive));
        }
        let detail: Box<dyn View> = if page == Page::Licenses {
            Box::new(ContentArea::pane(detail))
        } else {
            Box::new(
                Scroll::new(self.core.scrolls[page.index()].clone())
                    .content(if collection {
                        ContentArea::pane(detail).maximum_width(self.theme.get().layout.form_width)
                    } else { ContentArea::pane(detail) }),
            )
        };
        let content: Box<dyn View> = if wide {
            Box::new(
                NavigationSplitView::new(Scroll::vertical(self.sidebar()), detail)
                    .fixed_sidebar(ui_size::SIDEBAR + self.theme.get().spacing.extra_large)
                    .shows_divider(false),
            )
        } else {
            Box::new(detail)
        };
        Box::new(
            Surface::app().content(
                VStack::new()
                    .alignment(StackAlignment::Stretch)
                    .gap(StackGap::None)
                    .child(content.layout().flex_grow(1.0))
                    .child(Toolbar::bottom(self.responsive_footer(compact))),
            ),
        )
    }
    fn ensure_cached(&self, bounds: Rect) {
        let wide = bounds.size.width >= ui_size::WIDE;
        let revision = self.core.revision.get();
        let compact = bounds.size.width < ui_size::COMPACT;
        let needs = self.cached.borrow().as_ref().is_none_or(|c| {
            c.revision != revision
                || c.wide != wide
                || c.compact != compact
                || c.theme != self.theme.get()
        });
        if needs {
            *self.cached.borrow_mut() = Some(Cached {
                revision,
                wide,
                compact,
                theme: self.theme.get(),
                view: self.root(wide, compact),
            });
        }
    }
    fn modal(&self) -> Option<appcore::viewkit::components::Dialog<VStack>> {
        let model = self.core.model.borrow();
        let modal = model.dialog?;
        let queue = self.core.clone();
        let mut content = Self::stack();
        content = if modal == Modal::Disagree {
            content
                .child(Text::styled(self.language.text("Quit Installer?", "インストーラーを終了しますか？"), TextRole::TitleSmall))
                .child(Self::paragraph(
                    self.language.text("No changes will be made to your disk.", "ディスクには変更を加えません。"),
                ))
                .child(
                    HStack::new()
                        .gap(StackGap::Small)
                        .child(self.core.button(self.language.text("Back to Terms", "利用規約に戻る"), Action::DismissDialog))
                        .child(
                            self.core
                                .button(self.language.text("Quit Installer", "インストーラーを終了"), Action::Quit)
                                .style(ButtonStyle::Danger),
                        ),
                )
        } else {
            content
                .child(Text::styled(self.language.text("Confirm Installation", "インストールの最終確認"), TextRole::TitleSmall))
                .child(Self::paragraph(
                    model
                        .plan
                        .as_ref()
                        .map_or(self.language.text("An installation plan is required.", "インストール計画が必要です。").into(), |p| {
                            match self.language {
                                Language::English => format!("Install on {}? {}", p.target.name, p.erased_data),
                                Language::Japanese => format!("{} にインストールしますか？\n{}", p.target.name, p.erased_data),
                            }
                        }),
                ))
                .child(
                    HStack::new()
                        .gap(StackGap::Small)
                        .child(self.core.button(self.language.text("Cancel", "キャンセル"), Action::DismissDialog))
                        .child(
                            self.core
                                .button(self.language.text("Erase and Install", "消去してインストール"), Action::ConfirmInstall)
                                .style(ButtonStyle::Danger),
                        ),
                )
        };
        Some(
            appcore::viewkit::components::Dialog::new()
                .accessibility_label(if modal == Modal::Disagree {
                    self.language.text("Quit Installer?", "インストーラーを終了しますか？")
                } else {
                    self.language.text("Confirm Installation", "インストールの最終確認")
                })
                .on_dismiss(move || queue.submit(Action::DismissDialog))
                .content(content),
        )
    }
    fn modal_bounds(bounds: Rect) -> Rect {
        let width = (bounds.size.width - UiSpacing::DEFAULT.double_extra_large).clamp(0.0, ui_size::PROMPT_WIDTH);
        let height = (bounds.size.height - UiSpacing::DEFAULT.double_extra_large).clamp(0.0, ui_size::PROMPT_HEIGHT);
        Rect::new(
            bounds.origin.x + (bounds.size.width - width) * 0.5,
            bounds.origin.y + (bounds.size.height - height) * 0.5,
            width,
            height,
        )
    }
}
impl View for InstallerView {
    fn measure(&self, constraints: Constraints, _: &mut MeasureContext<'_>) -> Size {
        constraints.constrain(constraints.maximum)
    }
    fn paint(&self, bounds: Rect, context: &mut PaintContext<'_>) {
        self.theme.set(*context.theme);
        self.core.flush();
        self.ensure_cached(bounds);
        self.cached
            .borrow()
            .as_ref()
            .unwrap()
            .view
            .paint(bounds, context);
        if let Some(dialog) = self.modal() {
            Rectangle::new()
                .color(RectangleColor::Custom(context.theme.shell.scrim))
                .paint(bounds, context);
            dialog.paint(Self::modal_bounds(bounds), context);
        }
    }
    fn handle_event(
        &self,
        bounds: Rect,
        event: &ViewEvent,
        context: &mut EventContext<'_>,
    ) -> EventResult {
        self.theme.set(*context.theme());
        self.ensure_cached(bounds);
        let result = if let Some(dialog) = self.modal() {
            let _ = dialog.handle_event(Self::modal_bounds(bounds), event, context);
            EventResult::Consumed
        } else {
            self.cached
                .borrow()
                .as_ref()
                .unwrap()
                .view
                .handle_event(bounds, event, context)
        };
        if self.core.flush() {
            context.request_redraw();
        }
        result
    }
}
fn bytes(value: u64) -> String {
    format!("{:.1} GiB", value as f64 / 1073741824.0)
}


#[cfg(test)]
mod localization_tests {
    use super::*;
    use appcore::viewkit::{draw_command::DisplayList, typography::TextMeasurer};

    #[test]
    fn preview_shows_disk_protection_and_a_reachable_close_action() {
        for (language, close, next, reason) in [
            (Language::English, "Close", "Continue", "Running system or installation media"),
            (Language::Japanese, "閉じる", "続ける", "起動中のシステムまたはインストールメディアです。"),
        ] {
            let core = Controller::new();
            let mut model = core.model.borrow_mut();
            model.page = Page::Destination;
            model.inventory = Some(crate::tests::inventory());
            drop(model);
            for theme in [Theme::LIGHT, Theme::DARK] {
                for width in [360.0, 1040.0] {
                    let view = InstallerView::new(core.clone(), language);
                    let mut list = DisplayList::new();
                    let mut nodes = Vec::new();
                    let mut measurer = TextMeasurer::new();
                    view.paint(Rect::new(0.0, 0.0, width, 740.0),
                        &mut PaintContext::new(&mut list, &theme, &theme.typography, &mut measurer)
                            .with_accessibility_nodes(&mut nodes));
                    let button = nodes.iter().find(|node| node.role == AccessibilityRole::Button
                        && node.label.as_deref() == Some(close) && node.enabled).unwrap();
                    assert!(button.bounds.origin.x + button.bounds.size.width <= width);
                    assert!(nodes.iter().any(|node| node.label.as_deref() == Some(reason)));
                    assert!(!nodes.iter().any(|node| node.label.as_deref() == Some(next)));
                    for name in ["Installation media", "Target disk"] {
                        assert!(nodes.iter().any(|node| node.label.as_deref() == Some(name)
                            && node.role != AccessibilityRole::Button));
                    }
                }
            }
        }
    }

    #[test]
    fn welcome_and_terms_expose_localized_labels_and_identify_the_original_document() {
        for (language, started, terms, agree, notice) in [
            (Language::English, "Get Started", "Terms of Use", "Continue", "Document language: Japanese"),
            (Language::Japanese, "はじめる", "利用規約", "続ける", "文書の言語は日本語です"),
        ] {
            let core = Controller::new();
            let theme = Theme::current();
            let mut measurer = TextMeasurer::new();
            let mut render = |page, width| {
                core.model.borrow_mut().page = page;
                let view = InstallerView::new(core.clone(), language);
                let mut list = DisplayList::new();
                let mut nodes = Vec::new();
                view.paint(Rect::new(0.0, 0.0, width, 740.0),
                    &mut PaintContext::new(&mut list, &theme, &theme.typography, &mut measurer)
                        .with_accessibility_nodes(&mut nodes));
                nodes
            };
            let welcome = render(Page::Welcome, 1000.0);
            assert!(welcome.iter().any(|node| node.role == AccessibilityRole::Button
                && node.label.as_deref() == Some(started) && node.enabled));
            let terms_nodes = render(Page::Terms, 550.0);
            assert!(terms_nodes.iter().any(|node| node.label.as_deref() == Some(terms)));
            assert!(terms_nodes.iter().any(|node| node.label.as_deref() == Some(notice)));
            for page in [Page::Terms, Page::Privacy] {
                let nodes = render(page, 1040.0);
                assert!(nodes.iter().any(|node| node.label.as_deref() == Some("適用範囲")));
                assert!(!nodes.iter().any(|node| node.label.as_deref().is_some_and(|s| s.starts_with('#'))));
            }
            let button = terms_nodes.iter().find(|node| node.role == AccessibilityRole::Button
                && node.label.as_deref() == Some(agree) && node.enabled).unwrap();
            assert!(button.bounds.origin.x + button.bounds.size.width <= 550.0);
        }
    }
}
