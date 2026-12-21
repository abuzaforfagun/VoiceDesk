import { lazy, Suspense } from "react";
import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import Layout from "./components/Layout";
import { AuthProvider, useAuth } from "./features/authentication/AuthContext";
import LoginPage from "./features/authentication/LoginPage";
import DetailPage from "./features/conversations/DetailPage";
import HistoryPage from "./features/conversations/HistoryPage";
import AnalyticsPage from "./features/dashboard/AnalyticsPage";
const VoicePage = lazy(() => import("./features/voice/VoicePage"));

function Routed() {
  const { user, loading } = useAuth();
  if (loading) return <p className="p-6 text-slate-500">Loading…</p>;
  if (!user) return <LoginPage />;
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route index element={<Suspense fallback={null}><VoicePage /></Suspense>} />
        <Route path="history" element={<HistoryPage />} />
        <Route path="history/:id" element={<DetailPage />} />
        <Route path="analytics" element={<AnalyticsPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Route>
    </Routes>
  );
}

export default function App() {
  return (
    <BrowserRouter>
      <AuthProvider>
        <Routed />
      </AuthProvider>
    </BrowserRouter>
  );
}

