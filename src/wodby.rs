//! Settings for running on Wodby, which the application applies only when Wodby runs it.

use std::env;

/// The networks of Wodby's ingress, which terminates HTTPS and passes the visitor's address and
/// scheme in `X-Forwarded-*` headers. Kubernetes pods talk over private networks, so the
/// application trusts those. `TRUSTED_PROXIES`, a comma-separated list of addresses or networks,
/// replaces the list. Outside Wodby, the list is left to the application.
pub fn proxies() -> Option<Vec<String>> {
    if let Some(list) = env::var("TRUSTED_PROXIES").ok().filter(|list| !list.trim().is_empty()) {
        return Some(list.split(',').map(|proxy| proxy.trim().to_owned()).collect());
    }
    env::var_os("WODBY_APP_SERVICE_NAME")?;

    Some(
        [
            "10.0.0.0/8",
            "172.16.0.0/12",
            "192.168.0.0/16",
            "100.64.0.0/10",
            "fc00::/7",
        ]
        .map(String::from)
        .to_vec(),
    )
}

/// The hosts a Wodby environment answers on: its routes and custom domains, which Wodby passes in
/// `WODBY_HOSTS` as a JSON array, the service's own name inside the environment, and `APP_URL`'s
/// host. Outside Wodby it returns `None`, which keeps Laravel's default of `APP_URL`'s host and its
/// subdomains.
pub fn hosts(app_url: &str) -> Option<Vec<String>> {
    let service = env::var("WODBY_APP_SERVICE_NAME")
        .ok()
        .filter(|name| !name.is_empty())?;

    let mut hosts: Vec<String> = env::var("WODBY_HOSTS")
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    hosts.push(service);
    if let Some(host) = url::Url::parse(app_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
    {
        hosts.push(host);
    }

    Some(hosts)
}
