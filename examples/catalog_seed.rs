use fuce::Provider;

fn main() -> anyhow::Result<()> {
    let requested = std::env::args().skip(1).collect::<Vec<_>>();
    for name in &requested {
        anyhow::ensure!(
            Provider::by_name(name)
                .and_then(Provider::license)
                .is_some(),
            "Unsupported seed provider: {name}"
        );
    }
    let mut catalog = Vec::new();
    for provider in Provider::ALL
        .iter()
        .copied()
        .filter(|provider| provider.license().is_some())
        .filter(|provider| {
            requested.is_empty() || requested.iter().any(|name| name == provider.name())
        })
    {
        let entries = provider.fetch()?;
        eprintln!("{}: {}", provider.name(), entries.len());
        catalog.extend(entries);
    }
    serde_json::to_writer(std::io::stdout().lock(), &catalog)?;
    Ok(())
}
