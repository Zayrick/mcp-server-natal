pub(crate) fn md_value(value: impl ToString) -> String {
    let value = value.to_string();
    let value = if value.is_empty() { "-" } else { &value };
    value
        .replace("\r\n", "<br>")
        .replace('\n', "<br>")
        .replace('|', "\\|")
}

pub(crate) fn table(headers: &[&str], rows: Vec<Vec<String>>) -> String {
    let mut output = vec![
        format!(
            "| {} |",
            headers.iter().map(md_value).collect::<Vec<_>>().join(" | ")
        ),
        format!(
            "| {} |",
            headers
                .iter()
                .map(|_| "---")
                .collect::<Vec<_>>()
                .join(" | ")
        ),
    ];
    output.extend(rows.into_iter().map(|row| {
        format!(
            "| {} |",
            row.into_iter()
                .map(md_value)
                .collect::<Vec<_>>()
                .join(" | ")
        )
    }));
    output.join("\n")
}

pub(crate) fn join(sections: Vec<Option<String>>) -> String {
    sections
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(crate) fn report(title: &str, sections: Vec<Option<String>>, boundary: &str) -> String {
    format!("# {title}\n\n{}\n\n边界: {boundary}", join(sections))
}
