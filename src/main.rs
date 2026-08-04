// Append SAUCE data to an XBIN file and write the record as a copy.
// Copyright (C) 2026  Xubiod
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use std::{fs::{self, File}, io::{Read, Write}, path::Path};

use bstr::BString;
use icy_sauce::{SauceDate, SauceRecordBuilder};

#[derive(serde::Deserialize)]
struct Row<'a> {
    filename: &'a str,
    character: &'a str,
    date: &'a str,
    palette: &'a str,
    font: &'a str,
    username: &'a str,
    sketch: &'a str
}

const FILES_LOCATION:  &str = "./files/";
const SAUCED_LOCATION: &str = "./sauced/";

const SAUCE_AUTHOR: &str = "Xubiod";
const SAUCE_GROUP:  &str = "Xubiod";

const NOT_IN_LOSPEC: [&str; 4] = ["VGA", "One Bit", "Custom", "Modified VGA"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rdr = csv::ReaderBuilder::new().has_headers(false).from_path("mapping.csv")?;

    for (idx, result) in rdr.records().enumerate() {
        let record = result?;

        let mut row: Row = record.deserialize(None)?;

        row.character = row.character.trim();
        row.date      = row.date.trim();
        row.palette   = row.palette.trim();
        row.font      = row.font.trim();
        row.username  = row.username.trim();
        row.sketch    = row.sketch.trim();

        let sauce = SauceRecordBuilder::default()
            .data_type(icy_sauce::SauceDataType::XBin)
            .title(BString::from(row.character))?
            .author(BString::from(SAUCE_AUTHOR))?
            .group(BString::from(SAUCE_GROUP))?
            .date({
                let splits: Vec<i32> = row.date.split("/")
                    .map(|s| s.parse::<i32>().unwrap_or(0))
                    .collect();

                SauceDate::new(
                    splits[0],
                    (splits[1] & 0xFF).clamp(1, 12) as u8,
                    (splits[2] & 0xFF).clamp(1, 31) as u8)
            })
            .add_comment(BString::from(format!("For user {} on artfight.net.", row.username)))?
            .add_comment(BString::from(format!("Font: {}.", row.font)))?
            .add_comment(BString::from(format!("Palette: {}{}.", row.palette, {
                if !NOT_IN_LOSPEC.contains(&row.palette) { " from Lospec" } else { "" }
            })))?
            .add_comment(BString::from(
                if row.sketch == "Sketch" {
                    "Sketch was done in Procreate, textmode was overpainted."
                } else {
                    "No sketch was done (no overpaint)."
                }
            ))?
            .build();
        
        let mut file = File::open(Path::new(&format!("{}{}", FILES_LOCATION, row.filename)))?;
        let mut buffer: Vec<u8> = vec![];
        file.read_to_end(&mut buffer)?;
        sauce.write(&mut buffer)?;

        let mut sauced = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(format!("{}ATK{:02}.XB", SAUCED_LOCATION, idx))?;

        sauced.write_all(&buffer)?;
    }

    Ok(())
}
