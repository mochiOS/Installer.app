mod backend;
mod native;
mod controller;
mod documents;
mod engine;
mod image_manifest;
mod deployment;
mod target_data;
mod model;
#[cfg(test)]
mod tests;
mod ui;
use appcore::localization::Language;
use appcore::prelude::*;
use std::rc::Rc;
struct InstallerApp {
    core: Rc<controller::Controller>,
    language: Language,
}
impl App for InstallerApp {
    type Body = ui::InstallerView;
    fn new() -> Self {
        Self {
            core: controller::Controller::new(),
            language: Language::current(),
        }
    }
    fn window(&self) -> WindowOptions {
        WindowOptions::new(if self.core.model.borrow().installation_enabled {
            self.language.text("Install mochiOS Kinako", "mochiOS Kinako のインストール")
        } else {
            self.language.text("mochiOS Installer Preview", "mochiOS インストーラーのプレビュー")
        })
            .size_profile(appcore::viewkit::app::WindowProfile::Wizard)
            .resizable(true)
    }
    fn close_requested(&mut self) -> bool {
        self.core.can_close()
    }
    fn body(&self, _: &ViewContext) -> Self::Body {
        ui::InstallerView::new(self.core.clone(), self.language)
    }
}
fn main() -> Result<(), ViewKitError> {
    appcore::run::<InstallerApp>()
}
