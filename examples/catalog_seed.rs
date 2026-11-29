use fuce::Provider;

fn main() -> anyhow::Result<()> {
    let mut catalog = Vec::new();
    for provider in Provider::ALL
        .iter()
        .copied()
        .filter(|provider| provider.license().is_some())
    {
        let entries = provider.fetch()?;
        eprintln!("{}: {}", provider.name(), entries.len());
        catalog.extend(entries);
    }
    serde_json::to_writer(std::io::stdout().lock(), &catalog)?;
    Ok(())
}
