use anyhow::{bail, Result};
use ipnetwork::IpNetwork;

pub struct CidrParser;

impl CidrParser {
    /// Expands a CIDR range into URLs for each IP and port combination.
    ///
    /// Port 443 generates `https://IP:443`, all others generate `http://IP:PORT`.
    /// Returns an error if the total URL count would exceed `max`.
    pub fn expand(cidr: &str, ports: &[u16], max: usize) -> Result<Vec<String>> {
        let network: IpNetwork = cidr.parse()?;
        let ip_count = network.iter().count();
        let total = ip_count * ports.len();

        if total > max {
            bail!(
                "CIDR expansion would produce {} URLs ({}  IPs x {} ports), exceeding max of {}",
                total,
                ip_count,
                ports.len(),
                max
            );
        }

        let mut urls = Vec::with_capacity(total);
        for ip in network.iter() {
            for &port in ports {
                let scheme = if port == 443 { "https" } else { "http" };
                urls.push(format!("{}://{}:{}", scheme, ip, port));
            }
        }

        Ok(urls)
    }
}
