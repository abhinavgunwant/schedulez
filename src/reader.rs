use std::{ path::Path, collections::HashSet };

use calamine::{ Reader as CalamineReader, open_workbook, Xlsx, Data };

use crate::types::Day;

#[derive(Debug, Default, Clone)]
pub struct ScheduledElement {
    pub text: String,
    pub prefer_days: Vec<Day>,
    pub avoid_days: Vec<Day>,
}

#[derive(Debug, Default, Clone)]
pub struct Reader {
    /// Name of the elements that are being schedules
    ///
    /// On the excel, it's represented by the value next to the
    /// "Scheduled Elements" cell.
    pub elements_name: String,
    pub elements: Vec<ScheduledElement>,
}

impl Reader {
    pub fn read(&mut self, file_path: &Path) {
        println!("Reading workbook {}", file_path.to_str().unwrap());

        let mut workbook: Xlsx<_> = open_workbook(file_path)
            .expect("cannot open file!");

        println!("Reading workbook {}", file_path.to_str().unwrap());

        for (sheet, range) in workbook.worksheets().iter() {
            println!("Reading sheet {}", sheet);

            if !range.is_empty() && range.used_cells().count() > 0 {
                let mut name_col_index = 0;
                let mut avoid_col_index = 1;

                for (i,row) in range.rows().enumerate() {
                    // Assuming the top row will always contain headings
                    if i == 0 {
                        for (j, col) in row.iter().enumerate() {
                            if let Data::String(val) = col {
                                match val.to_uppercase().as_str() {
                                    "NAME" => { name_col_index = j; }
                                    "AVOID" | "AVOID_DAYS" | "AVOID DAYS" => {
                                        avoid_col_index = j;
                                    }

                                    _ => {}
                                }
                            }
                        }

                        continue;
                    }

                    if row.is_empty() {
                        continue;
                    }

                    let mut element = ScheduledElement::default();

                    let mut days: HashSet<String> = HashSet::<String>::new();

                    // Actual data insertion takes place here:
                    for (j, cell) in row.iter().enumerate() {
                        match cell {
                            calamine::Data::String(data) => {
                                if j == name_col_index {
                                    element.text = data.clone();
                                }

                                if j == avoid_col_index {
                                    if data.contains(",") {
                                        days = data.split(",")
                                            .map(|s| s.trim().to_string())
                                            .collect();
                                    } else {
                                        days.insert(data.clone());
                                    }
                                }

                                if j > avoid_col_index {
                                    days.insert(data.clone());
                                }
                            }

                            _ => {}
                        }
                    }

                    element.avoid_days = days.drain()
                        .map(|s| Day::from(s.as_str()))
                        .collect();

                    println!("{:?}", element);

                    self.elements.push(element);
                }
            }

            break;
        }
    }
}

