//! Shared download progress rendering. Consumers own update state,
//! translation, numeric formatting and the accent color.
use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferProgress {
    received: u64,
    total: u64,
}

impl TransferProgress {
    pub fn new(received: u64, total: u64) -> Self {
        let total = total.max(1);
        Self {
            received: received.min(total),
            total,
        }
    }

    pub fn received(self) -> u64 {
        self.received
    }

    pub fn total(self) -> u64 {
        self.total
    }

    pub fn remaining(self) -> u64 {
        self.total - self.received
    }

    pub fn percent(self) -> u64 {
        (u128::from(self.received) * 100 / u128::from(self.total)) as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferLabels {
    pub progress: &'static str,
    pub of: &'static str,
    pub remaining: &'static str,
    pub verifying: &'static str,
}

const CSS: &str = include_str!("transfer.css");

#[component]
pub fn TransferProgressView(
    progress: TransferProgress,
    labels: TransferLabels,
    received: String,
    total: String,
    remaining: String,
    percent: String,
    // Kabar's --accent is a pale container, so the bar takes the role
    // token for brand ink first.
    #[props(default = "var(--ui-brand, var(--accent))")] accent: &'static str,
) -> Element {
    rsx! {
        div { class: "update-transfer", style: "--study-transfer-accent: {accent}",
            style { {CSS} }
            div { class: "update-transfer-line",
                span { bdi { dir: "ltr", "{received}" } " {labels.of} " bdi { dir: "ltr", "{total}" } }
                strong { bdi { dir: "ltr", "{percent}%" } }
            }
            progress {
                aria_label: labels.progress,
                max: "{progress.total()}",
                value: "{progress.received()}",
            }
            if progress.remaining() > 0 {
                span { class: "muted small", "{labels.remaining} " bdi { dir: "ltr", "{remaining}" } }
            } else {
                span { class: "muted small", "{labels.verifying}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_missing_totals_retries_and_large_sizes() {
        let pending = TransferProgress::new(0, 0);
        assert_eq!(
            (pending.received(), pending.total(), pending.percent()),
            (0, 1, 0)
        );
        let partial = TransferProgress::new(3, 8);
        assert_eq!((partial.remaining(), partial.percent()), (5, 37));
        let complete = TransferProgress::new(u64::MAX, u64::MAX - 1);
        assert_eq!(
            (
                complete.received(),
                complete.remaining(),
                complete.percent()
            ),
            (u64::MAX - 1, 0, 100)
        );
    }

    #[test]
    fn renders_numeric_bounds_and_localized_copy() {
        fn host() -> Element {
            rsx! {
                TransferProgressView {
                    progress: TransferProgress::new(1, 3),
                    labels: TransferLabels {
                        progress: "تقدم التنزيل", of: "من", remaining: "فاضل", verifying: "التحقق",
                    },
                    received: "١ MB",
                    total: "٣ MB",
                    remaining: "٢ MB",
                    percent: "٣٣",
                }
            }
        }
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        let html = dioxus::ssr::render(&dom);
        assert!(html.contains("aria-label=\"تقدم التنزيل\""));
        assert!(html.contains("max=\"3\"") && html.contains("value=\"1\""));
        assert!(html.contains("dir=\"ltr\">٣٣%") && html.contains("فاضل"));
        assert!(!html.contains("التحقق"));
        // Without an app accent the bar takes the brand ink role first.
        assert!(
            html.contains("--study-transfer-accent: var(--ui-brand, var(--accent))"),
            "{html}"
        );
    }
}
