use std::collections::HashSet;

pub fn validate_kenyan_numbers(numbers: &[String]) -> Vec<String> {
    let mut valid = Vec::new();
    let mut seen = HashSet::new();

    for number in numbers {
        if let Some(normalized) = normalize_kenyan_number(number) {
            if seen.insert(normalized.clone()) {
                valid.push(normalized);
            }
        }
    }

    valid
}

pub fn normalize_kenyan_number(number: &str) -> Option<String> {
    let cleaned = number.trim().replace([' ', '-', '(', ')', '+'], "");
    
    // Check different Kenyan number formats
    if cleaned.starts_with("254") && cleaned.len() == 12 {
        // Already in 254... format
        if is_valid_kenyan_mobile(&cleaned[3..]) {
            return Some(cleaned);
        }
    } else if cleaned.starts_with('0') && cleaned.len() == 10 {
        // 0712345678 format
        let without_zero = &cleaned[1..];
        if is_valid_kenyan_mobile(without_zero) {
            return Some(format!("254{}", without_zero));
        }
    } else if cleaned.len() == 9 {
        // 712345678 format
        if is_valid_kenyan_mobile(&cleaned) {
            return Some(format!("254{}", cleaned));
        }
    }

    None
}

fn is_valid_kenyan_mobile(number: &str) -> bool {
    // Kenyan mobile numbers start with 7 (Safaricom, Airtel) or 1 (Telkom)
    number.len() == 9 && 
    (number.starts_with('7') || number.starts_with('1')) &&
    number.chars().all(|c| c.is_ascii_digit())
}

#[allow(dead_code)]
pub fn calculate_sms_count(message: &str) -> usize {
    if message.is_empty() {
        return 0;
    }

    let length = message.len();
    
    // Simple SMS counting - assume GSM 7-bit for basic ASCII
    let is_basic_ascii = message.chars().all(|c| c.is_ascii() && !c.is_control() || c == '\n' || c == '\r');
    
    if is_basic_ascii {
        if length <= 160 {
            1
        } else {
            (length + 152) / 153 // 153 chars per SMS for concatenated messages
        }
    } else {
        // Unicode (UCS-2) encoding
        if length <= 70 {
            1
        } else {
            (length + 66) / 67 // 67 chars per SMS for concatenated Unicode messages
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_kenyan_number() {
        assert_eq!(normalize_kenyan_number("0712345678"), Some("254712345678".to_string()));
        assert_eq!(normalize_kenyan_number("254712345678"), Some("254712345678".to_string()));
        assert_eq!(normalize_kenyan_number("712345678"), Some("254712345678".to_string()));
        assert_eq!(normalize_kenyan_number("123456789"), None); // Invalid - doesn't start with 7 or 1
    }

    #[test]
    fn test_calculate_sms_count() {
        assert_eq!(calculate_sms_count("Hello"), 1);
        assert_eq!(calculate_sms_count(&"a".repeat(160)), 1);
        assert_eq!(calculate_sms_count(&"a".repeat(161)), 2);
    }
}