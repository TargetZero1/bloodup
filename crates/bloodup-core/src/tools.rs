#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    PackageManager,
    CliTool,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolSpec {
    pub name: &'static str,
    pub kind: ToolKind,
    pub github_repo: &'static str,
    pub summary: &'static str,
    pub checksums_file: &'static str,
    pub has_linux_baseline: bool,
}

impl ToolSpec {
    pub fn anomaly_manifest_url(&self, base_url: &str) -> String {
        let base = base_url.trim_end_matches('/');
        format!("{base}/release/{}/cli/stable.json", self.name)
    }
}

pub const TOOL_CATALOG: &[ToolSpec] = &[
    ToolSpec {
        name: "thorn",
        kind: ToolKind::PackageManager,
        github_repo: "anomalyco/thorn",
        summary: "Package manager and build system written in Blood (macOS 26+)",
        checksums_file: "SHA256SUMS",
        has_linux_baseline: false,
    },
    ToolSpec {
        name: "bgrep",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Fast regex search tool written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bfd",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Fast file finder written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bdu",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Disk usage inspector written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bjq",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "JSON processor written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bawk",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Text processing tool written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bpm",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Process manager utility written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bcsv",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "CSV inspection and query tool written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bdiff",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Fast diff utility written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bsort",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Fast line sorter written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "btoml",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "TOML query and validation tool written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "blood-tools",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Bundled Blood CLI utilities",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bbat",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Syntax-highlighting file viewer with git marks and paging, in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bbench",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "CLI and systems benchmarking tool with output parity gates, in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bfzf",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Non-interactive stdin-to-stdout fuzzy line filter, written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "blood-loc",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Fast parallel code line counter, written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "blood-sd",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Find-and-replace CLI with atomic in-place writes, written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bmd",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Markdown and GFM renderer for terminals and HTML5, written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bsed",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Stream editor for scripted text edits in the C locale, in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
    ToolSpec {
        name: "bwc",
        kind: ToolKind::CliTool,
        github_repo: "anomalyco/blood",
        summary: "Streaming line, word, byte, and character counter, written in Blood",
        checksums_file: "SHA256SUMS.txt",
        has_linux_baseline: true,
    },
];

pub fn find_tool(name: &str) -> Option<&'static ToolSpec> {
    let needle = name.trim().to_ascii_lowercase();
    TOOL_CATALOG.iter().find(|spec| spec.name == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_thorn_and_all_nineteen_cli_tools() {
        assert_eq!(TOOL_CATALOG.len(), 20);
        let thorn = find_tool("thorn").unwrap();
        assert_eq!(
            thorn.anomaly_manifest_url("https://anoma.ly/"),
            "https://anoma.ly/release/thorn/cli/stable.json"
        );
        assert_eq!(thorn.checksums_file, "SHA256SUMS");
        assert!(find_tool("bgrep").unwrap().has_linux_baseline);
        assert!(find_tool("bbat").unwrap().has_linux_baseline);
        assert!(find_tool("bwc").unwrap().has_linux_baseline);
        assert!(find_tool("missing").is_none());
    }
}
