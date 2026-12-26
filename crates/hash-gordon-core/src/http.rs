#[doc = include_str!("../docs/api/head.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    #[doc = include_str!("../docs/api/head_method.md")]
    pub method: String,
    #[doc = include_str!("../docs/api/head_path.md")]
    pub path: String,
    #[doc = include_str!("../docs/api/head_host.md")]
    pub host: String,
    #[doc = include_str!("../docs/api/head_length.md")]
    pub length: usize,
}

impl Head {
    #[doc = include_str!("../docs/api/head_read.md")]
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let mut lines = text.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, path) = (first.next()?.to_owned(), first.next()?.to_owned());
        let mut head = Self { method, path, host: String::new(), length: 0 };
        lines.try_for_each(|line| head.field(line))?;
        Some(head)
    }

    fn field(&mut self, line: &str) -> Option<()> {
        let Some((name, value)) = line.split_once(':') else { return Some(()) };
        if name.eq_ignore_ascii_case("host") {
            value.trim().clone_into(&mut self.host);
        } else if name.eq_ignore_ascii_case("content-length") {
            self.length = value.trim().parse().ok()?;
        }
        Some(())
    }

    #[doc = include_str!("../docs/api/head_allows.md")]
    #[must_use]
    pub fn allows(&self, host: &str, secret: &str) -> bool {
        let asked = self.path.strip_prefix('/');
        self.host == host && asked == Some(secret)
    }
}
