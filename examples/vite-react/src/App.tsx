import { useEffect, useMemo, useState } from "react";
import type React from "react";

declare const prism: {
  storage: {
    get(key: string): string | null;
    set(key: string, value: string): void;
  };
};

type Priority = "high" | "medium" | "low";
type Filter = "all" | "active" | "completed";
type Todo = {
  id: number;
  text: string;
  done: boolean;
  priority: Priority;
  tag: string;
};

const STORAGE_KEY = "vite-react-todos";
const starterTodos: Todo[] = [
  { id: 1, text: "Review the new product brief", done: false, priority: "high", tag: "Work" },
  { id: 2, text: "Prepare slides for Friday's sync", done: false, priority: "medium", tag: "Work" },
  { id: 3, text: "Book a table for dinner", done: true, priority: "low", tag: "Personal" },
];

function loadTodos(): Todo[] {
  try {
    const stored = prism.storage.get(STORAGE_KEY);
    return stored ? (JSON.parse(stored) as Todo[]) : starterTodos;
  } catch {
    return starterTodos;
  }
}

function NavButton({ children, selected, onClick, count }: { children: React.ReactNode; selected?: boolean; onClick: () => void; count?: number }) {
  return <button type="button" className={`nav-item ${selected ? "selected" : ""}`} onClick={onClick}>{children}{count !== undefined && <b>{count}</b>}</button>;
}

function StatCard({ icon, tone, label, value, detail, note }: { icon: string; tone: string; label: string; value: string | number; detail: string; note: string }) {
  return <div className="stat-card"><div className={`stat-icon ${tone}`}>{icon}</div><div><small>{label}</small><strong>{value}</strong><span className={tone === "purple" ? "neutral" : "positive"}>{detail} <em>{note}</em></span></div></div>;
}

function App() {
  const [todos, setTodos] = useState<Todo[]>(loadTodos);
  const [draft, setDraft] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [activeTag, setActiveTag] = useState("All tasks");

  useEffect(() => {
    prism.storage.set(STORAGE_KEY, JSON.stringify(todos));
  }, [todos]);

  const completed = todos.filter((todo) => todo.done).length;
  const active = todos.length - completed;
  const progress = todos.length ? Math.round((completed / todos.length) * 100) : 0;
  const workCount = todos.filter((todo) => todo.tag === "Work").length;
  const personalCount = todos.filter((todo) => todo.tag === "Personal").length;
  const visibleTodos = useMemo(
    () => todos.filter((todo) => {
      const matchesFilter = filter === "all"
        || (filter === "active" && !todo.done)
        || (filter === "completed" && todo.done);
      const matchesTag = activeTag === "All tasks" || todo.tag === activeTag;
      return matchesFilter && matchesTag;
    }),
    [activeTag, filter, todos],
  );

  function addTodo(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const text = draft.trim();
    if (!text) return;
    const tag = activeTag === "All tasks" ? "Work" : activeTag;
    setTodos((current) => [{ id: Date.now(), text, done: false, priority: "medium", tag }, ...current]);
    setDraft("");
  }

  function selectTag(tag: string) {
    setActiveTag(tag);
    setFilter("all");
  }

  function toggleTodo(id: number) {
    setTodos((current) => current.map((todo) => todo.id === id ? { ...todo, done: !todo.done } : todo));
  }

  function removeTodo(id: number) {
    setTodos((current) => current.filter((todo) => todo.id !== id));
  }

  function clearCompleted() {
    setTodos((current) => current.filter((todo) => !todo.done));
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand"><span className="brand-mark">*</span><span>flowlist</span></div>
        <div className="profile"><div className="avatar">AM</div><div><strong>Alex Morgan</strong><small>Personal workspace</small></div><span className="dots">...</span></div>
        <nav>
          <p className="nav-label">WORKSPACE</p>
          <NavButton selected={activeTag === "All tasks"} onClick={() => selectTag("All tasks")} count={todos.length}><span>ALL</span>All tasks</NavButton>
          <NavButton selected={activeTag === "Today"} onClick={() => selectTag("Today")} count={active}><span>TOD</span>Today</NavButton>
          <NavButton selected={activeTag === "Upcoming"} onClick={() => selectTag("Upcoming")}><span>UP</span>Upcoming</NavButton>
          <p className="nav-label">LISTS</p>
          <NavButton selected={activeTag === "Work"} onClick={() => selectTag("Work")} count={workCount}><i className="dot violet" />Work</NavButton>
          <NavButton selected={activeTag === "Personal"} onClick={() => selectTag("Personal")} count={personalCount}><i className="dot orange" />Personal</NavButton>
          <NavButton onClick={() => undefined}><span>+</span>Add new list</NavButton>
        </nav>
        <div className="sidebar-footer"><span>CMD</span><div><strong>Keyboard shortcuts</strong><small>Work faster with shortcuts</small></div><span>&gt;</span></div>
      </aside>

      <main className="main-content">
        <header className="topbar"><div className="breadcrumbs"><span>Workspace</span><b>/</b><strong>{activeTag}</strong></div><div className="top-actions"><button type="button" className="icon-button" aria-label="Search">?</button><button type="button" className="icon-button" aria-label="Notifications">!</button><div className="mini-avatar">AM</div></div></header>
        <div className="content-wrap">
          <section className="welcome"><div><span className="eyebrow">MONDAY, JUNE 16, 2025</span><h1>Good morning, Alex <span>*</span></h1><p>Make today count. You have {active} tasks waiting for you.</p></div><button type="button" className="primary-button" onClick={() => document.querySelector<HTMLInputElement>(".task-input")?.focus()}>+ New task</button></section>

          <section className="stats-grid">
            <StatCard icon="ALL" tone="blue" label="Total tasks" value={todos.length} detail="Up 12%" note="vs last week" />
            <StatCard icon="OK" tone="green" label="Completed" value={completed} detail="Up 8%" note="vs last week" />
            <StatCard icon="%" tone="purple" label="Completion rate" value={`${progress}%`} detail="Keep going" note="you're doing great" />
            <div className="streak-card"><div><small>Current streak</small><strong>7 <em>days</em></strong><span>Best: 14 days</span></div><div className="flame">*</div></div>
          </section>

          <section className="dashboard-grid">
            <div className="tasks-panel panel">
              <div className="panel-heading"><div><h2>{activeTag}</h2><p>{visibleTodos.length} tasks in this list</p></div><button type="button" className="more-button" aria-label="More options">...</button></div>
              <div className="filters"><button type="button" className={filter === "all" ? "active" : ""} onClick={() => setFilter("all")}>All <b>{todos.length}</b></button><button type="button" className={filter === "active" ? "active" : ""} onClick={() => setFilter("active")}>In progress <b>{active}</b></button><button type="button" className={filter === "completed" ? "active" : ""} onClick={() => setFilter("completed")}>Completed <b>{completed}</b></button></div>
              <form className="task-form" onSubmit={addTodo}><span>+</span><input className="task-input" value={draft} onChange={(event) => setDraft(event.target.value)} placeholder="Add a new task..." /><button type="submit">Add task</button></form>
              <div className="task-list">
                {visibleTodos.length === 0 ? <div className="empty-state"><span>OK</span><strong>Nothing here</strong><small>Enjoy the clear space or add a new task.</small></div> : visibleTodos.map((todo) => <div className={`task-row ${todo.done ? "is-done" : ""}`} key={todo.id}><button type="button" className={`check ${todo.done ? "checked" : ""}`} onClick={() => toggleTodo(todo.id)} aria-label={todo.done ? "Mark incomplete" : "Mark complete"}>{todo.done ? "OK" : ""}</button><div className="task-copy"><strong>{todo.text}</strong><span><i className={`dot ${todo.tag === "Work" ? "violet" : "orange"}`} />{todo.tag}<em className={`priority ${todo.priority}`}>{todo.priority}</em></span></div><button type="button" className="delete-task" onClick={() => removeTodo(todo.id)} aria-label={`Remove ${todo.text}`}>x</button></div>)}
              </div>
              {completed > 0 && <button type="button" className="clear-completed" onClick={clearCompleted}>Clear completed tasks</button>}
            </div>
            <div className="right-column"><div className="progress-panel panel"><div className="panel-heading"><div><h2>Daily progress</h2><p>You're on a roll</p></div><span className="progress-percent">{progress}%</span></div><div className="progress-ring" style={{ background: `conic-gradient(#7568ee ${progress}%, #eeedf7 ${progress}% 100%)` }}><div><strong>{completed}</strong><small>of {todos.length} done</small></div></div><p className="progress-message">{progress >= 50 ? "Great momentum! Keep it up." : "A small step is still progress."}</p><div className="progress-bar"><span style={{ width: `${Math.max(progress, 4)}%` }} /></div></div><div className="tip-panel panel"><span className="tip-icon">*</span><div><strong>Focus tip</strong><p>Break larger tasks into smaller steps to make progress feel effortless.</p></div><button type="button" aria-label="Next tip">&gt;</button></div></div>
          </section>
        </div>
      </main>
    </div>
  );
}

export default App;
