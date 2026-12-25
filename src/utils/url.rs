
use psl::{List, Psl};

// TODO: clean it and rename according...
pub fn clean(path: impl Into<String>) -> Vec<String> {
    path
        .into()
        .trim_matches('/')
        .split("/")
        .map(|s| String::from(s))
        .filter(|v| v.ne(""))
        .collect::<Vec<String>>()
}

pub fn extract_subdomain(host_or_url: &str) -> String {
    let Some(host) = host_or_url
        .trim()
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(host_or_url.trim())
        .split('/')
        .next()
        .and_then(|h| h.split(':').next())
    else {
        return String::new();
    };

    let host_lower = host.to_ascii_lowercase();
    let Some(domain) = List.domain(host_lower.as_bytes()) else {
        return String::new();
    };

    let domain_bytes = domain.as_bytes();
    let host_bytes = host_lower.as_bytes();
    if host_bytes.len() <= domain_bytes.len() {
        return String::new();
    }

    let prefix = &host_bytes[..host_bytes.len() - domain_bytes.len()];
    let trimmed = prefix.strip_suffix(b".").unwrap_or(prefix);
    
    String::from_utf8_lossy(trimmed).into_owned()
}



#[cfg(test)]
mod url {
    use crate::utils::url::extract_subdomain;

    #[test]
    pub fn test_extract_subdomain() {
        assert_eq!(extract_subdomain("api.example.com"), "api");
        assert_eq!(extract_subdomain("a.b.example.co.za"), "a.b");
        assert_eq!(extract_subdomain("https://api.example.com:8443/v1"), "api");
        assert_eq!(extract_subdomain("example.co.za"), String::new());
    }
}