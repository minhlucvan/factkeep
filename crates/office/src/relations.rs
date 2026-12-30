//! Which part belongs to which, and what kind of file it is.

use std::collections::HashSet;

use crate::package::Package;
use crate::reading::OutsideLink;
use crate::room::Room;
use crate::xml::{Event, Reader, Space};
use crate::{Kind, Refusal};

/// A link from one part to another, or out of the file.
pub struct Link {
    pub id: String,
    /// The last word of its type, such as `worksheet`.
    pub kind: String,
    pub target: String,
    pub outside: bool,
    from: String,
}

impl Link {
    /// The part it leads to.
    pub fn part(&self) -> Result<String, Refusal> {
        let wrong = |problem: &str| Refusal::Broken { at: self.from.clone(), problem: problem.to_owned() };
        if self.outside {
            return Err(wrong("a part that it needs is outside of the file"));
        }
        let mut steps: Vec<&str> = Vec::new();
        if !self.target.starts_with('/') {
            steps.extend(self.from.split('/'));
            steps.pop();
        }
        for step in self.target.split('/') {
            match step {
                "" | "." => {}
                ".." => drop(steps.pop().ok_or_else(|| wrong("a link leads out of the package"))?),
                step => steps.push(step),
            }
        }
        Ok(steps.join("/").replace("%20", " "))
    }
}

/// The links of a part. The empty name stands for the package itself.
pub fn links(package: &Package, from: &str) -> Result<Vec<Link>, Refusal> {
    let (folder, file) =
        from.rsplit_once('/').map_or((String::new(), from), |(folder, file)| (format!("{folder}/"), file));
    let list = format!("{folder}_rels/{file}.rels");
    if !package.has(&list) {
        return Ok(Vec::new());
    }
    let text = package.text(&list)?;
    let mut reader = Reader::new(&list, &text)?;
    let mut links = Vec::new();
    while let Some(event) = reader.next()? {
        let Event::Start(tag) = event else { continue };
        if tag.is(Space::Relations, "Relationship") {
            package.room.take_one::<Link>(tag.at.len())?;
            let get = |name: &str| tag.get(name).ok_or_else(|| reader.broken("a link is not whole"));
            links.push(Link {
                id: get("Id")?,
                kind: get("Type")?.rsplit('/').next().unwrap_or_default().to_owned(),
                target: get("Target")?,
                outside: tag.get("TargetMode").is_some_and(|mode| mode == "External"),
                from: from.to_owned(),
            });
        }
    }
    Ok(links)
}

/// A package that is known to be an Office file.
pub struct File<'a> {
    pub package: Package<'a>,
    pub kind: Kind,
    /// The part that everything starts from.
    pub main: String,
    pub macros: bool,
    pub signed: bool,
}

impl<'a> File<'a> {
    pub fn open(bytes: &'a [u8], room: &'a Room<'a>) -> Result<Self, Refusal> {
        let package = Package::open(bytes, room)?;
        if !package.has("[Content_Types].xml") {
            return Err(Refusal::NotOffice);
        }
        let start = links(&package, "")?.into_iter().find(|link| link.kind == "officeDocument");
        let main = start.ok_or(Refusal::NotOffice)?.part()?;
        let types = types(&package)?;
        let of_main =
            types.iter().find(|(name, _)| name.eq_ignore_ascii_case(&main)).map(|(_, kind)| kind.as_str());
        let of_main = of_main.ok_or(Refusal::NotOffice)?;
        let kind = if of_main.contains("sheet.binary") {
            return Err(Refusal::Old(".xlsb", ".xlsx"));
        } else if of_main.contains("spreadsheetml") || of_main.contains("ms-excel") {
            Kind::Excel
        } else if of_main.contains("wordprocessingml") || of_main.contains("ms-word") {
            Kind::Word
        } else if of_main.contains("presentationml") || of_main.contains("ms-powerpoint") {
            Kind::PowerPoint
        } else {
            return Err(Refusal::NotOffice);
        };
        let macro_part = |name: &str| {
            let name = name.to_ascii_lowercase();
            name.ends_with("vbaproject.bin") || name.contains("/macrosheets/")
        };
        let macros =
            package.names().any(macro_part) || types.iter().any(|(_, kind)| kind.contains("vbaProject"));
        let signed = package.names().any(|name| name.to_ascii_lowercase().starts_with("_xmlsignatures/"));
        Ok(Self { package, kind, main, macros, signed })
    }

    /// Every link that leads out of the file.
    pub fn outside_links(&self) -> Result<Vec<OutsideLink>, Refusal> {
        let mut found: Vec<OutsideLink> = Vec::new();
        for name in self.package.names() {
            let Some((folder, file)) = name.rsplit_once('/') else { continue };
            let Some(file) = file.strip_suffix(".rels") else { continue };
            let from = folder.strip_suffix("_rels").unwrap_or(folder).to_owned() + file;
            for link in links(&self.package, &from)?.into_iter().filter(|link| link.outside) {
                found.push(OutsideLink { target: link.target, loads: link.kind != "hyperlink" });
            }
        }
        Ok(found)
    }

    /// The parts that may hold words, without those that were read and those that only say how things look.
    pub fn not_read(&self, read: &[String]) -> Vec<String> {
        let read: HashSet<String> = read.iter().map(|name| name.to_ascii_lowercase()).collect();
        let looks = [
            "styles",
            "settings",
            "webSettings",
            "fontTable",
            "numbering",
            "calcChain",
            "presProps",
            "viewProps",
            "tableStyles",
        ];
        let known = |name: &str| {
            let file = name.rsplit('/').next().unwrap_or(name);
            name == "[Content_Types].xml"
                || name.ends_with(".rels")
                || name.contains("/theme/")
                || name.contains("/printerSettings/")
                || file.strip_suffix(".xml").is_some_and(|file| looks.contains(&file))
                || read.contains(&name.to_ascii_lowercase())
        };
        self.package.names().filter(|name| !known(name)).map(str::to_owned).collect()
    }
}

/// The type of each part that the package names one by one.
fn types(package: &Package) -> Result<Vec<(String, String)>, Refusal> {
    let text = package.text("[Content_Types].xml")?;
    let mut reader = Reader::new("[Content_Types].xml", &text)?;
    let mut types = Vec::new();
    while let Some(event) = reader.next()? {
        let Event::Start(tag) = event else { continue };
        if let (true, Some(name), Some(kind)) =
            (tag.is(Space::Types, "Override"), tag.get("PartName"), tag.get("ContentType"))
        {
            package.room.take_one::<(String, String)>(name.len() + kind.len())?;
            types.push((name.trim_start_matches('/').to_owned(), kind));
        }
    }
    Ok(types)
}
