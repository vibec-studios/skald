use super::draft::Done;
use toml_edit::{Array, ArrayOfTables, InlineTable, Item, TableLike, Value};

pub(super) fn put(table: &mut dyn TableLike, path: &[&str], value: Option<&Value>) -> Done {
    let [first, rest @ ..] = path else { return Ok(()) };
    if rest.is_empty() {
        let Some(v) = value else {
            table.remove(first);
            return Ok(());
        };
        if let Some(Item::Value(old)) = table.get_mut(first) {
            let decor = old.decor().clone();
            *old = v.clone();
            *old.decor_mut() = decor;
            return Ok(());
        }
        table.insert(first, Item::Value(v.clone()));
        return Ok(());
    }
    if table.get(first).is_none() {
        if value.is_none() {
            return Ok(());
        }
        table.insert(first, toml_edit::value(InlineTable::new()));
    }
    match table.get_mut(first) {
        Some(Item::ArrayOfTables(all)) => tables(all, first, rest, value),
        Some(Item::Value(Value::Array(all))) => array(all, first, rest, value),
        inner => {
            let inner = inner.and_then(Item::as_table_like_mut);
            put(inner.ok_or_else(|| format!("'{first}' is not a table"))?, rest, value)
        }
    }
}
fn entry<'a>(list: &str, path: &'a [&'a str], len: usize, more: bool) -> Result<(usize, &'a [&'a str]), String> {
    let (nr, rest) = path.split_first().ok_or_else(|| format!("'{list}' is a list"))?;
    let nr = nr.parse::<usize>().map_err(|_| format!("'{list}' is a list, name one of its entries: {list}.0"))?;
    if nr < len || more && rest.is_empty() && nr == len {
        return Ok((nr, rest));
    }
    Err(format!("'{list}' has {len} entries, counted from 0, and none with the number {nr}"))
}
fn tables(all: &mut ArrayOfTables, list: &str, path: &[&str], value: Option<&Value>) -> Done {
    let (nr, rest) = entry(list, path, all.len(), value.is_some())?;
    match (rest, value) {
        ([], None) => drop(all.remove(nr)),
        ([], Some(v)) => {
            let new = v.as_inline_table().cloned().map(InlineTable::into_table);
            let mut new =
                new.ok_or_else(|| format!("the entries of '{list}' are tables, such as {{ title = \"Rope\" }}"))?;
            match all.get_mut(nr) {
                Some(old) => {
                    *new.decor_mut() = old.decor().clone();
                    *old = new;
                }
                None => all.push(new),
            }
        }
        (rest, value) => {
            if let Some(one) = all.get_mut(nr) {
                return put(one, rest, value);
            }
        }
    }
    Ok(())
}
fn array(all: &mut Array, list: &str, path: &[&str], value: Option<&Value>) -> Done {
    let (nr, rest) = entry(list, path, all.len(), value.is_some())?;
    match (rest, value) {
        ([], None) => drop(all.remove(nr)),
        ([], Some(v)) if nr == all.len() => all.push(v.clone()),
        ([], Some(v)) => drop(all.replace(nr, v.clone())),
        (rest, value) => {
            let one = all.get_mut(nr).and_then(Value::as_inline_table_mut);
            return put(one.ok_or_else(|| format!("'{list}.{nr}' is not a table"))?, rest, value);
        }
    }
    Ok(())
}
