# Setup Instructions

## 1. Get Clerk API Keys (Free)

1. Go to https://clerk.com and sign up
2. Create a new application
3. Go to API Keys section
4. Copy your keys

## 2. Configure Frontend

Edit `frontend/.env.local`:

```bash
NEXT_PUBLIC_API_URL=http://localhost:8000
NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY=pk_test_your_actual_key_here
CLERK_SECRET_KEY=sk_test_your_actual_key_here
```

## 3. Install & Run Frontend

```bash
cd frontend
npm install
npm run dev
```

Visit http://localhost:3000

## 4. Configure Backend (Optional for now)

Edit `backend/.env`:

```bash
AT_USERNAME=sandbox
AT_API_KEY=your_africastalking_api_key
```

## 5. Install & Run Backend

```bash
cd backend
pip install -r requirements.txt
uvicorn main:app --reload
```

Backend runs on http://localhost:8000

## SMS Provider Setup (Later)

For production SMS sending:

1. Sign up at https://africastalking.com or https://celcomafrica.com
2. Get API credentials
3. Register a Sender ID (~KES 7,000)
4. Add credentials to backend/.env

## Testing Without SMS Provider

The app works without SMS credentials - it will simulate sending for development.
