use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use laravel::http::client::{self, reqwest};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;

const MAX_BYTES: usize = 256 * 1024;
const MAX_REDIRECTS: usize = 5;
const MAX_TITLE_CHARS: usize = 255;

/// Returns `None` when the page has no usable title or the URL points inside our own network.
pub async fn fetch(url: &str) -> laravel::Result<Option<String>> {
    if !points_to_the_public_web(url) {
        return Ok(None);
    }

    // The URL comes from a user, so every address the request touches is checked:
    // hostnames when they resolve, literal IPs and redirect targets before they are followed.
    let mut chunks = client::get(url)
        .timeout(10.seconds())
        .configure_transport(|transport| {
            transport
                .dns_resolver(std::sync::Arc::new(PublicResolver))
                .redirect(reqwest::redirect::Policy::custom(|attempt| {
                    if attempt.previous().len() >= MAX_REDIRECTS || !points_to_the_public_web(attempt.url().as_str()) {
                        attempt.stop()
                    } else {
                        attempt.follow()
                    }
                }))
        })
        .ensure_successful()
        .stream()
        .await?
        .chunks();

    let mut html = Vec::new();

    while html.len() < MAX_BYTES
        && let Some(chunk) = chunks.try_next().await?
    {
        html.extend_from_slice(&chunk);
    }

    Ok(parse(&String::from_utf8_lossy(&html)))
}

pub fn parse(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open = lower.find("<title")?;
    let start = open + lower[open..].find('>')? + 1;
    let end = start + lower[start..].find("</title")?;

    let title = decode_entities(&html[start..end]);
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");

    // A replacement character means the page is not UTF-8; a garbled title is worse than none.
    if title.is_empty() || title.contains('\u{FFFD}') {
        return None;
    }

    Some(title.chars().take(MAX_TITLE_CHARS).collect())
}

fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn points_to_the_public_web(url: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(url) else {
        return false;
    };

    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }

    let Some(host) = url.host_str() else {
        return false;
    };

    match host.trim_matches(['[', ']']).parse::<IpAddr>() {
        Ok(ip) => is_public(ip),
        Err(_) => !host.eq_ignore_ascii_case("localhost"),
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(mapped) => is_public_v4(mapped),
            None => is_public_v6(ip),
        },
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();

    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || a == 0
        || (a == 100 && (64..128).contains(&b))
        || (a == 198 && (18..20).contains(&b))
        || a >= 240)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];

    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00
        || (first & 0xffc0) == 0xfe80)
}

struct PublicResolver;

impl reqwest::dns::Resolve for PublicResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let addresses: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|address| is_public(address.ip()))
                .collect();

            if addresses.is_empty() {
                return Err("the host does not resolve to a public address".into());
            }

            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_trimmed_and_decoded() {
        let html = "<html><head><TITLE lang=\"ja\">\n  Rust &amp; Laravel\n 入門 </TITLE></head></html>";

        assert_eq!(parse(html).as_deref(), Some("Rust & Laravel 入門"));
        assert_eq!(parse("<p>no title</p>"), None);
        assert_eq!(parse("<title>  </title>"), None);
    }

    #[test]
    fn only_public_web_addresses_are_fetched() {
        assert!(points_to_the_public_web("https://example.com/article"));
        assert!(points_to_the_public_web("http://93.184.216.34/"));

        for url in [
            "http://localhost:8000/",
            "http://127.0.0.1/",
            "http://10.0.0.5/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/",
            "http://[::ffff:127.0.0.1]/",
            "http://[fd00::1]/",
            "ftp://example.com/",
            "file:///etc/passwd",
        ] {
            assert!(!points_to_the_public_web(url), "{url} should be refused");
        }
    }
}
