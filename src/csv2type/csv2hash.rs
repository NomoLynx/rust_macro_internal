use std::collections::HashMap;

use parser_lib::csv::*;
use proc_macro2::TokenStream;
use syn::Ident;
use syn::LitStr;

use crate::init_args::*;
use crate::utils::*;
use quote::quote;

/// Pair each key with its value. Identical rows collapse; a key with two values is an error.
fn unique_pairs<'a>(keys: &[&'a str], values: &[&'a str]) -> Result<Vec<(&'a str, &'a str)>, String> {
    let mut seen = HashMap::new();
    let mut pairs = Vec::new();
    for (&key, &value) in keys.iter().zip(values) {
        match seen.insert(key, value) {
            None => pairs.push((key, value)),
            Some(previous) if previous == value => {}
            Some(previous) => return Err(format!("key '{key}' maps to both '{previous}' and '{value}'")),
        }
    }
    Ok(pairs)
}

fn create_map_inserter(keys: &Vec<&str>, values: &Vec<&str>, key_converter_function:&str, value_converter_function:&str) -> TokenStream {
    let key_converter_function = Ident::new(key_converter_function, proc_macro2::Span::call_site());
    let value_converter_function = Ident::new(value_converter_function, proc_macro2::Span::call_site());
    
    let null_in_key = keys.iter().any(|k| k.is_empty());
    let null_in_value = values.iter().any(|v| v.is_empty());

    let inserts: Vec<_> = keys.iter().zip(values.iter()).map(|(k, v)| {
        let key_litstr = LitStr::new(*k, proc_macro2::Span::call_site());
        let value_litstr = LitStr::new(*v, proc_macro2::Span::call_site());
        if null_in_key || null_in_value {
            quote! {
                map.insert(#key_converter_function(#key_litstr), #value_converter_function(#value_litstr));
            }
        }
        else {
            quote! {
                map.insert(#key_converter_function(#key_litstr).unwrap(), #value_converter_function(#value_litstr).unwrap());
            }
        }
        
    }).collect();

    quote! {
        #(#inserts)*
    }
}

pub fn expand(args : InitArgs3) -> TokenStream {
    let path = match get_file_pathbuf(args.get_path()) {
        Ok(n) => n,
        Err(e) => return e.into(),
    };

    match parse_csv_file(path.display().to_string().as_str()) {
        Ok(csv_file) => {
            let key_col_name = args.get_tag().to_string();
            let value_col_name = args.get_tag2().to_string();

            let key_col = csv_file.get_column_by_name(&key_col_name);
            let value_col = csv_file.get_column_by_name(&value_col_name);

            match (key_col, value_col) {
                (Some(keys), Some(values)) => {
                    let pairs = match unique_pairs(&keys, &values) {
                        Ok(pairs) => pairs,
                        Err(error) => {
                            return to_error(&format!("{error} in CSV file '{}'", path.display())).into();
                        }
                    };
                    let (keys, values): (Vec<&str>, Vec<&str>) = pairs.into_iter().unzip();
                    let key_type = infer_column(keys.clone());
                    let value_type = infer_column(values.clone());

                    let key_converter_func = match convert_function(&key_type.0) {
                        Some(f) => f,
                        None => {
                            let err_msg = format!(
                                "No converter found for inferred key type '{:?}'",
                                key_type.0
                            );
                            return to_error(&err_msg).into();
                        }
                    };
                    let value_converter_func = match convert_function(&value_type.0) {
                        Some(f) => f,
                        None => {
                            let err_msg = format!(
                                "No converter found for inferred value type '{:?}'",
                                value_type.0
                            );
                            return to_error(&err_msg).into();
                        }
                    };

                    let inserter = create_map_inserter(&keys, &values, &key_converter_func, &value_converter_func);

                    quote! {
                        {
                            let mut map = ::std::collections::HashMap::new();
                            #inserter
                            map
                        }
                    }
                }
                _ => {
                    let err_msg = format!(
                        "Failed to find columns '{}' or '{}' in CSV file '{}'",
                        key_col_name,
                        value_col_name,
                        path.display()
                    );
                    
                    return to_error(&err_msg).into();
                }
            }
        }
        Err(e) => {
            let err_msg = format!(
                "Failed to parse CSV file '{}': {:?}",
                path.display(),
                e
            );
            
            to_error(&err_msg).into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::unique_pairs;

    #[test]
    fn unique_pairs_collapses_identical_rows_and_rejects_conflicts() {
        let pairs = unique_pairs(&["add", "add", "sext.w"], &["ADD", "ADD", "ADDIW"]).unwrap();
        assert_eq!(pairs, [("add", "ADD"), ("sext.w", "ADDIW")]);
        let error = unique_pairs(&["add", "add"], &["ADD", "SUB"]).unwrap_err();
        assert!(error.contains("'add'"), "{error}");
    }
}