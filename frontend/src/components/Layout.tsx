import { NavLink, Outlet } from "react-router-dom";
import { useAuth } from "../features/authentication/AuthContext";

const link = ({ isActive }: { isActive: boolean }) =>
  `rounded-lg px-3 py-1.5 text-sm ${isActive ? "bg-slate-800 text-white" : "text-slate-400 hover:text-white"}`;

export default function Layout() {
  const { user, logout } = useAuth();
  return (
    <div className="min-h-screen">
      <header className="flex items-center justify-between border-b border-slate-800 px-6 py-3">
        <nav className="flex items-center gap-2">
          <span className="mr-4 font-semibold">VoiceDesk</span>
          <NavLink to="/" end className={link}>Assistant</NavLink>
          <NavLink to="/history" className={link}>History</NavLink>
          <NavLink to="/analytics" className={link}>Analytics</NavLink>
        </nav>
        <div className="flex items-center gap-3 text-sm text-slate-400">
          {user?.name}
          <button onClick={logout} className="rounded-lg px-3 py-1.5 hover:text-white">Sign out</button>
        </div>
      </header>
      <main className="p-6"><Outlet /></main>
    </div>
  );
}
