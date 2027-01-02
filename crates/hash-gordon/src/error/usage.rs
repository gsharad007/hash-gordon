#[doc = include_str!("../../docs/api/usage.md")]
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Usage {
    #[doc = include_str!("../../docs/errors/unknown_command.md")]
    #[error(
        "expected: verify, watch, autostart, detect, browser, icons, menu, scan or add (see --help)"
    )]
    UnknownCommand,
    #[doc = include_str!("../../docs/errors/installing.md")]
    #[error("expected: {0} install, or {0} remove")]
    Installing(&'static str),
    #[doc = include_str!("../../docs/errors/autostart_usage.md")]
    #[error("expected: autostart on [watch options], or autostart off")]
    AutostartUsage,
    #[doc = include_str!("../../docs/errors/asked.md")]
    #[error("expected: scan <file or folder>..., or add <folder>...")]
    Asked,
    #[doc = include_str!("../../docs/errors/no_file.md")]
    #[error("give one file to verify")]
    NoFile,
    #[doc = include_str!("../../docs/errors/no_value.md")]
    #[error("{0} needs a value")]
    NoValue(String),
    #[doc = include_str!("../../docs/errors/not_a_number.md")]
    #[error("{0} wants a number")]
    NotANumber(String),
    #[doc = include_str!("../../docs/errors/unknown_option.md")]
    #[error("unknown option {0}")]
    UnknownOption(String),
    #[doc = include_str!("../../docs/errors/twice.md")]
    #[error("{0} is given twice")]
    Twice(String),
    #[doc = include_str!("../../docs/errors/expect.md")]
    #[error("--expect wants the hex digits of a hash")]
    Expect,
    #[doc = include_str!("../../docs/errors/url_without_online.md")]
    #[error("--url is only used with --online")]
    UrlWithoutOnline,
    #[doc = include_str!("../../docs/errors/url_not_plain.md")]
    #[error("--url wants a plain https:// address, with no user name or password")]
    UrlNotPlain,
    #[doc = include_str!("../../docs/errors/signature_without_key.md")]
    #[error("--signature needs --key")]
    SignatureWithoutKey,
}
