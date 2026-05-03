//! Dump bank metadata để verify parser khớp Python.
use tool_saoke_v2_lib::excel::load_bank_transactions;

fn main() {
    let datasets = ["202512", "202601", "202603", "20260402"];
    for ds in datasets {
        let folder = format!("../../ToolSaoKe/file/{ds}");
        let xlsx = std::fs::read_dir(&folder)
            .ok()
            .and_then(|d| {
                d.filter_map(|e| e.ok())
                    .find(|e| e.path().extension().and_then(|x| x.to_str()) == Some("xlsx"))
            });
        let Some(xlsx) = xlsx else {
            continue;
        };
        match load_bank_transactions(xlsx.path().to_str().unwrap()) {
            Ok((_, _, md)) => {
                println!("=== {} ===", ds);
                println!(" bank_vi   = {}", md.bank_name_vi);
                println!(" bank_en   = {}", md.bank_name_en);
                println!(" tax_code  = {}", md.tax_code);
                println!(" account#  = {}", md.account_number);
                println!(" name      = {}", md.account_name);
                println!(" currency  = {}", md.currency);
                println!(" period    = {:?} → {:?}", md.from_date, md.to_date);
                println!(" balance   open={:?}  close={:?}", md.opening_balance, md.closing_balance);
                println!(" totals    debit={:?}  credit={:?}", md.total_debits, md.total_credits);
                println!(" fees/vat  fees={:?}  vat={:?}", md.total_fees, md.total_vat);
            }
            Err(e) => println!("=== {} === ERROR: {}", ds, e),
        }
    }
}
