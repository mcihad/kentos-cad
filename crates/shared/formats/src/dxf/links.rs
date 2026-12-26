//! An object's web address as the format's hyperlink (docs/adr/9503): extended data of the application PE_URL, the
//! address first and, between braces, what it is called.

use kentos_contracts::{Attachment, is_web_address};

pub const APP: &str = "PE_URL";
/// The most characters an extended data text holds.
const MOST: usize = 255;

/// An address and the name shown for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub url: String,
    pub name: Option<String>,
}

impl Link {
    /// The first web address among an object's attachments: the format has one an object.
    pub fn of(list: &[Attachment]) -> Option<Self> {
        list.iter().find_map(|a| {
            let url = a.url.clone().filter(|u| is_web_address(u))?;
            let name = Some(a.name.trim())
                .filter(|n| !n.is_empty() && *n != url)
                .map(str::to_owned);
            Some(Self { url, name })
        })
    }

    /// Its groups; none for an address longer than the format's texts.
    pub fn groups(&self) -> Option<Vec<(i32, String)>> {
        if self.url.chars().count() > MOST || self.url.chars().any(char::is_control) {
            return None;
        }
        let mut out = vec![(1001, APP.to_owned()), (1000, self.url.clone())];
        if let Some(name) = &self.name {
            out.push((1002, "{".to_owned()));
            let name = name.chars().map(|c| if c.is_control() { ' ' } else { c });
            out.push((1000, name.take(MOST).collect()));
            out.push((1002, "}".to_owned()));
        }
        Some(out)
    }

    /// The link among an object's extended data; none for one that is no web address (a file, a view).
    pub fn read(groups: &[(i32, String)]) -> Option<Self> {
        let at = groups
            .iter()
            .position(|(c, v)| *c == 1001 && v.trim().eq_ignore_ascii_case(APP))?;
        let mut own = groups[at + 1..]
            .iter()
            .take_while(|(c, _)| *c != 1001)
            .filter(|(c, _)| *c == 1000)
            .map(|(_, v)| v.trim());
        let url = own.next().filter(|u| is_web_address(u))?.to_owned();
        let name = own.next().filter(|n| !n.is_empty()).map(str::to_owned);
        Some(Self { url, name })
    }

    pub fn attachment(&self) -> Attachment {
        Attachment {
            name: self.name.clone().unwrap_or_else(|| self.url.clone()),
            asset: None,
            file: None,
            url: Some(self.url.clone()),
            note: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(list: &[(i32, &str)]) -> Vec<(i32, String)> {
        list.iter().map(|(c, v)| (*c, (*v).to_owned())).collect()
    }

    #[test]
    fn a_link_is_its_address_and_its_name_between_braces() {
        let link = Link {
            url: "https://example.com/kapi".into(),
            name: Some("Kapı föyü".into()),
        };
        let want = g(&[
            (1001, "PE_URL"),
            (1000, "https://example.com/kapi"),
            (1002, "{"),
            (1000, "Kapı föyü"),
            (1002, "}"),
        ]);
        assert_eq!(link.groups().unwrap(), want);
        assert_eq!(Link::read(&want), Some(link));
        // Another application's texts are not its name; a file is no web address.
        let other = g(&[
            (1001, "PE_URL"),
            (1000, "http://a.b"),
            (1001, "BASKA"),
            (1000, "x"),
        ]);
        assert_eq!(Link::read(&other).unwrap().name, None);
        assert_eq!(
            Link::read(&g(&[(1001, "PE_URL"), (1000, "plan.dwg")])),
            None
        );
    }
}
