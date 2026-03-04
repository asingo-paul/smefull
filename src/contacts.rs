use crate::Contact;
use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct ImportContactsRequest {
    pub contacts: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug, Serialize)]
pub struct ImportContactsResponse {
    pub imported: usize,
    pub duplicates: usize,
    pub invalid: usize,
}

#[allow(dead_code)]
pub fn parse_csv_contacts(csv_content: &str) -> Vec<String> {
    let mut contacts = Vec::new();
    
    for line in csv_content.lines() {
        // Simple CSV parsing - split by comma and take potential phone numbers
        for field in line.split(',') {
            let trimmed = field.trim().trim_matches('"');
            // Check if field looks like a phone number
            if is_potential_phone_number(trimmed) {
                contacts.push(trimmed.to_string());
            }
        }
    }
    
    contacts
}

#[allow(dead_code)]
fn is_potential_phone_number(s: &str) -> bool {
    let cleaned = s.replace([' ', '-', '(', ')', '+'], "");
    cleaned.len() >= 9 && cleaned.chars().all(|c| c.is_ascii_digit())
}

#[allow(dead_code)]
pub fn deduplicate_contacts(contacts: &[Contact]) -> Vec<Contact> {
    let mut seen = std::collections::HashSet::new();
    let mut unique = Vec::new();
    
    for contact in contacts {
        if seen.insert(&contact.phone) {
            unique.push(contact.clone());
        }
    }
    
    unique
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_csv_contacts() {
        let csv = "Name,Phone,Email\nJohn,0712345678,john@example.com\nJane,254723456789,jane@example.com";
        let contacts = parse_csv_contacts(csv);
        assert_eq!(contacts.len(), 2);
        assert!(contacts.contains(&"0712345678".to_string()));
        assert!(contacts.contains(&"254723456789".to_string()));
    }

    #[test]
    fn test_is_potential_phone_number() {
        assert!(is_potential_phone_number("0712345678"));
        assert!(is_potential_phone_number("+254712345678"));
        assert!(is_potential_phone_number("254-712-345-678"));
        assert!(!is_potential_phone_number("john@example.com"));
        assert!(!is_potential_phone_number("John Doe"));
    }
}