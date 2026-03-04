// Global state
let contacts = [];
let currentMessage = '';

// DOM elements
const phoneInput = document.getElementById('phone-input');
const addPhoneBtn = document.getElementById('add-phone-btn');
const phoneError = document.getElementById('phone-error');
const contactsPreview = document.getElementById('contacts-preview');
const pickContactsBtn = document.getElementById('pick-contacts-btn');
const contactPickerError = document.getElementById('contact-picker-error');
const uploadZone = document.getElementById('upload-zone');
const fileInput = document.getElementById('file-input');
const messageInput = document.getElementById('message-input');
const charCount = document.getElementById('char-count');
const smsCount = document.getElementById('sms-count');
const encodingType = document.getElementById('encoding-type');
const costEstimate = document.getElementById('cost-estimate');
const recipientCount = document.getElementById('recipient-count');
const sendSmsBtn = document.getElementById('send-sms-btn');
const loadingOverlay = document.getElementById('loading-overlay');
const toast = document.getElementById('toast');
const toastMessage = document.getElementById('toast-message');

// Initialize app
document.addEventListener('DOMContentLoaded', function() {
    initializeEventListeners();
    updateUI();
});

function initializeEventListeners() {
    // Tab navigation
    document.querySelectorAll('.nav-tab').forEach(tab => {
        tab.addEventListener('click', () => switchTab(tab.dataset.tab));
    });

    // Manual phone entry
    addPhoneBtn.addEventListener('click', addPhoneNumber);
    phoneInput.addEventListener('keypress', (e) => {
        if (e.key === 'Enter') addPhoneNumber();
    });
    phoneInput.addEventListener('input', clearPhoneError);

    // Contact picker
    pickContactsBtn.addEventListener('click', pickContacts);

    // File upload
    uploadZone.addEventListener('click', () => fileInput.click());
    uploadZone.addEventListener('dragover', handleDragOver);
    uploadZone.addEventListener('dragleave', handleDragLeave);
    uploadZone.addEventListener('drop', handleFileDrop);
    fileInput.addEventListener('change', handleFileSelect);

    // Message composer
    messageInput.addEventListener('input', updateMessage);
    sendSmsBtn.addEventListener('click', sendSMS);
}

function switchTab(tabName) {
    // Update nav tabs
    document.querySelectorAll('.nav-tab').forEach(tab => {
        tab.classList.toggle('active', tab.dataset.tab === tabName);
    });

    // Update tab content
    document.querySelectorAll('.tab-content').forEach(content => {
        content.classList.toggle('active', content.id === `${tabName}-tab`);
    });

    // Load tab-specific data
    if (tabName === 'contacts') loadContacts();
    if (tabName === 'history') loadHistory();
}

function addPhoneNumber() {
    const phone = phoneInput.value.trim();
    
    if (!phone) {
        showPhoneError('Please enter a phone number');
        return;
    }

    if (!isValidKenyanNumber(phone)) {
        showPhoneError('Please enter a valid Kenyan phone number (e.g., 0712345678, 254712345678)');
        return;
    }

    const normalized = normalizeKenyanNumber(phone);
    if (contacts.includes(normalized)) {
        showPhoneError('This number is already in your contact list');
        return;
    }

    contacts.push(normalized);
    phoneInput.value = '';
    clearPhoneError();
    updateUI();
    
    // Haptic feedback
    if (navigator.vibrate) {
        navigator.vibrate(30);
    }

    showToast(`Added ${normalized}`, 'success');
}

function isValidKenyanNumber(phone) {
    const cleaned = phone.replace(/[\s\-\(\)\+]/g, '');
    
    // Check various Kenyan formats
    const patterns = [
        /^0[17]\d{8}$/,           // 0712345678
        /^254[17]\d{8}$/,        // 254712345678
        /^\+254[17]\d{8}$/,      // +254712345678
        /^[17]\d{8}$/            // 712345678
    ];
    
    return patterns.some(pattern => pattern.test(cleaned));
}

function normalizeKenyanNumber(phone) {
    let cleaned = phone.replace(/[\s\-\(\)\+]/g, '');
    
    if (cleaned.startsWith('254')) {
        return cleaned;
    } else if (cleaned.startsWith('0')) {
        return '254' + cleaned.slice(1);
    } else if (cleaned.match(/^[17]\d{8}$/)) {
        return '254' + cleaned;
    }
    
    return cleaned;
}

function showPhoneError(message) {
    phoneError.textContent = message;
    phoneError.classList.add('show');
}

function clearPhoneError() {
    phoneError.classList.remove('show');
}

async function pickContacts() {
    if (!('contacts' in navigator)) {
        contactPickerError.textContent = 'Contact Picker requires HTTPS and a modern Android browser';
        contactPickerError.classList.add('show');
        return;
    }

    try {
        const props = ['tel'];
        const selectedContacts = await navigator.contacts.select(props, { multiple: true });
        
        const phoneNumbers = selectedContacts
            .flatMap(contact => contact.tel || [])
            .filter(Boolean)
            .map(normalizeKenyanNumber)
            .filter(phone => isValidKenyanNumber(phone));
        
        // Add unique numbers
        const newContacts = phoneNumbers.filter(phone => !contacts.includes(phone));
        contacts.push(...newContacts);
        
        updateUI();
        
        if (navigator.vibrate) {
            navigator.vibrate(50);
        }
        
        showToast(`Added ${newContacts.length} contacts`, 'success');
    } catch (error) {
        console.error('Contact picker error:', error);
        showToast('Failed to access contacts', 'error');
    }
}

function handleDragOver(e) {
    e.preventDefault();
    uploadZone.classList.add('dragover');
}

function handleDragLeave(e) {
    e.preventDefault();
    uploadZone.classList.remove('dragover');
}

function handleFileDrop(e) {
    e.preventDefault();
    uploadZone.classList.remove('dragover');
    
    const files = e.dataTransfer.files;
    if (files.length > 0) {
        processFile(files[0]);
    }
}

function handleFileSelect(e) {
    const file = e.target.files[0];
    if (file) {
        processFile(file);
    }
}

async function processFile(file) {
    if (!file.name.match(/\.(csv|xlsx|xls)$/i)) {
        showToast('Please select a CSV or Excel file', 'error');
        return;
    }

    try {
        const text = await file.text();
        const phoneNumbers = parseCSVContacts(text);
        const validNumbers = phoneNumbers
            .map(normalizeKenyanNumber)
            .filter(phone => isValidKenyanNumber(phone));
        
        const newContacts = validNumbers.filter(phone => !contacts.includes(phone));
        contacts.push(...newContacts);
        
        updateUI();
        
        if (navigator.vibrate) {
            navigator.vibrate(50);
        }
        
        showToast(`Imported ${newContacts.length} contacts from ${file.name}`, 'success');
    } catch (error) {
        console.error('File processing error:', error);
        showToast('Failed to process file', 'error');
    }
}

function parseCSVContacts(csvText) {
    const phoneNumbers = [];
    const lines = csvText.split('\n');
    
    for (const line of lines) {
        const fields = line.split(',');
        for (const field of fields) {
            const trimmed = field.trim().replace(/"/g, '');
            if (isPotentialPhoneNumber(trimmed)) {
                phoneNumbers.push(trimmed);
            }
        }
    }
    
    return phoneNumbers;
}

function isPotentialPhoneNumber(str) {
    const cleaned = str.replace(/[\s\-\(\)\+]/g, '');
    return cleaned.length >= 9 && /^\d+$/.test(cleaned);
}

function updateMessage() {
    currentMessage = messageInput.value;
    updateMessageStats();
    updateSendButton();
}

function updateMessageStats() {
    const length = currentMessage.length;
    const smsInfo = calculateSMSInfo(currentMessage);
    const cost = (smsInfo.count * contacts.length * 0.30).toFixed(2);
    
    charCount.textContent = `${length} chars`;
    smsCount.textContent = `${smsInfo.count} SMS`;
    encodingType.textContent = smsInfo.encoding;
    costEstimate.textContent = `Est. KES ${cost}`;
}

function calculateSMSInfo(message) {
    if (!message) return { count: 0, encoding: 'GSM 7-bit' };
    
    const length = message.length;
    const isGSM7bit = isGSM7bitEncoding(message);
    
    if (isGSM7bit) {
        const count = length <= 160 ? 1 : Math.ceil(length / 153);
        return { count, encoding: 'GSM 7-bit' };
    } else {
        const count = length <= 70 ? 1 : Math.ceil(length / 67);
        return { count, encoding: 'Unicode (UCS-2)' };
    }
}

function isGSM7bitEncoding(message) {
    const gsm7bitChars = "@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !\"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà";
    const extendedChars = "^{}\\[~]|€";
    
    return Array.from(message).every(char => 
        gsm7bitChars.includes(char) || extendedChars.includes(char)
    );
}

function updateSendButton() {
    const canSend = currentMessage.trim() && contacts.length > 0;
    sendSmsBtn.disabled = !canSend;
}

function updateContactsPreview() {
    if (contacts.length > 0) {
        contactsPreview.innerHTML = `
            <div class="contact-item"><strong>${contacts.length} contact${contacts.length !== 1 ? 's' : ''} added</strong></div>
            ${contacts.slice(-5).reverse().map(contact =>
                `<div class="contact-item">${contact}</div>`
            ).join('')}
            ${contacts.length > 5 ?
                `<div class="contact-item" style="font-style: italic; color: #666;">
                    ...and ${contacts.length - 5} more
                </div>` : ''
            }
        `;
    } else {
        contactsPreview.innerHTML = '<div class="contact-item" style="color: #999;">No contacts added yet</div>';
    }
}

function updateUI() {
    recipientCount.textContent = contacts.length;
    updateContactsPreview();
    updateMessageStats();
    updateSendButton();
}

async function sendSMS() {
    if (!currentMessage.trim() || contacts.length === 0) return;
    
    showLoading(true);
    
    try {
        const response = await fetch('/api/sms/send', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({
                recipients: contacts,
                message: currentMessage
            })
        });
        
        const result = await response.json();
        
        if (result.success) {
            showToast(`✅ ${result.message}`, 'success');
            // Clear form
            messageInput.value = '';
            currentMessage = '';
            updateMessage();
        } else {
            showToast('❌ Failed to send SMS', 'error');
        }
    } catch (error) {
        console.error('SMS send error:', error);
        showToast('❌ Network error occurred', 'error');
    } finally {
        showLoading(false);
    }
}

function showLoading(show) {
    loadingOverlay.classList.toggle('hidden', !show);
}

function showToast(message, type = 'success') {
    toastMessage.textContent = message;
    toast.className = `toast ${type}`;
    toast.classList.add('show');
    
    setTimeout(() => {
        toast.classList.remove('show');
        setTimeout(() => {
            toast.classList.add('hidden');
        }, 300);
    }, 3000);
}

async function loadContacts() {
    try {
        const response = await fetch('/api/contacts');
        const contactsList = await response.json();
        
        const contactsGrid = document.getElementById('contacts-list');
        contactsGrid.innerHTML = contactsList.map(contact => `
            <div class="card">
                <h3>${contact.name || 'Unknown'}</h3>
                <p>${contact.phone}</p>
            </div>
        `).join('') || '<p>No contacts found</p>';
    } catch (error) {
        console.error('Failed to load contacts:', error);
    }
}

async function loadHistory() {
    try {
        const response = await fetch('/api/messages');
        const messages = await response.json();
        
        const historyGrid = document.getElementById('history-list');
        historyGrid.innerHTML = messages.map(msg => `
            <div class="card">
                <h3>${msg.recipients.length} Recipients</h3>
                <p>${msg.message.substring(0, 100)}${msg.message.length > 100 ? '...' : ''}</p>
                <small>Sent: ${new Date(msg.created_at).toLocaleString()}</small>
            </div>
        `).join('') || '<p>No messages sent yet</p>';
    } catch (error) {
        console.error('Failed to load history:', error);
    }
}