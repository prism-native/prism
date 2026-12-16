import { FormEvent, useEffect, useMemo, useState } from "react";

type Todo = { id: number; text: string; done: boolean; priority: "high" | "medium" | "low"; tag: string };
type Filter = "all" | "active" | "completed";
const STORAGE_KEY = "vite-react-todos";

const starterTodos: Todo[] = [
  { id: 1, text: "Review the new product brief", done: false, priority: "high", tag: "Work" },
  { id: 2, text: "Prepare slides for Friday's sync", done: false, priority: "medium", tag: "Work" },
  { id: 3, text: "Book a table for dinner", done: true, priority: "low", tag: "Personal" },
];

function App() {
  const [todos, setTodos] = useState<Todo[]>(() => {
    try {
      const saved = prism.storage.get(STORAGE_KEY);
      return saved ? JSON.parse(saved) as Todo[] : starterTodos;
    } catch { return starterTodos; }
  });
  const [draft, setDraft] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [activeTag, setActiveTag] = useState("All tasks");

  useEffect(() => { prism.storage.set(STORAGE_KEY, JSON.stringify(todos)); }, [todos]);

  const completed = todos.filter((todo) => todo.done).length;
  const active = todos.length - completed;
  const progress = todos.length ? Math.round((completed / todos.length) * 100) : 0;
  const visibleTodos = useMemo(() => todos.filter((todo) => {
    const matchesFilter = filter === "all" || (filter === "active" && !todo.done) || (filter === "completed" && todo.done);
    const matchesTag = activeTag === "All tasks" || todo.tag === activeTag;
    return matchesFilter && matchesTag;
  }), [todos, filter, activeTag]);

  function addTodo(event: FormEvent) {
    event.preventDefault();
    const text = draft.trim();
    if (!text) return;
    setTodos((current) => [{ id: Date.now(), text, done: false, priority: "medium", tag: activeTag === "All tasks" ? "Work" : activeTag }, ...current]);
    setDraft("");
  }

  function toggle(id: number) { setTodos((current) => current.map((todo) => todo.id === id ? { ...todo, done: !todo.done } : todo)); }
  function remove(id: number) { setTodos((current) => current.filter((todo) => todo.id !== id)); }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand"><span className="brand-mark">✦</span><span>flowlist</span></div>
        <div className="profile"><div className="avatar">AM</div><div><strong>Alex Morgan</strong><small>Personal workspace</small></div><span className="dots">•••</span></div>
        <nav>
          <p className="nav-label">WORKSPACE</p>
          {["All tasks", "Today", "Upcoming"].map((item) => <button className={`nav-item ${activeTag === item ? "selected" : ""}`} key={item} onClick={() => { setActiveTag(item); setFilter("all"); }}><span>{item === "All tasks" ? "▦" : item === "Today" ? "◷" : "⌁"}</span>{item}<b>{item === "All tasks" ? todos.length : item === "Today" ? active : ""}</b></button>)}
          <p className="nav-label">LISTS</p>
          <button className={`nav-item ${activeTag === "Work" ? "selected" : ""}`} onClick={() => setActiveTag("Work")}><i className="dot violet" />Work<span className="nav-spacer" />{todos.filter((todo) => todo.tag === "Work").length}</button>
          <button className={`nav-item ${activeTag === "Personal" ? "selected" : ""}`} onClick={() => setActiveTag("Personal")}><i className="dot orange" />Personal<span className="nav-spacer" />{todos.filter((todo) => todo.tag === "Personal").length}</button>
          <button className="nav-item muted"><span>＋</span>Add new list</button>
        </nav>
        <div className="sidebar-footer"><span>⌘</span><div><strong>Keyboard shortcuts</strong><small>Work faster with shortcuts</small></div><span>›</span></div>
      </aside>

      <main className="main-content">
        <header className="topbar"><div className="breadcrumbs"><span>Workspace</span><b>/</b><strong>{activeTag}</strong></div><div className="top-actions"><button className="icon-button">⌕</button><button className="icon-button">♧</button><div className="mini-avatar">AM</div></div></header>
        <div className="content-wrap">
          <section className="welcome"><div><span className="eyebrow">MONDAY, JUNE 16, 2025</span><h1>Good morning, Alex <span>✦</span></h1><p>Make today count. You have {active} tasks waiting for you.</p></div><button className="primary-button" onClick={() => document.querySelector<HTMLInputElement>(".task-input")?.focus()}>＋ New task</button></section>

          <section className="stats-grid">
            <div className="stat-card"><div className="stat-icon blue">▦</div><div><small>Total tasks</small><strong>{todos.length}</strong><span className="positive">↑ 12% <em>vs last week</em></span></div></div>
            <div className="stat-card"><div className="stat-icon green">✓</div><div><small>Completed</small><strong>{completed}</strong><span className="positive">↑ 8% <em>vs last week</em></span></div></div>
            <div className="stat-card"><div className="stat-icon purple">◷</div><div><small>Completion rate</small><strong>{progress}%</strong><span className="neutral">Keep going <em>you're doing great</em></span></div></div>
            <div className="streak-card"><div><small>Current streak</small><strong>7 <em>days</em></strong><span>Best: 14 days</span></div><div className="flame">♨</div></div>
          </section>

          <section className="dashboard-grid">
            <div className="tasks-panel panel"><div className="panel-heading"><div><h2>{activeTag}</h2><p>{visibleTodos.length} tasks in this list</p></div><button className="more-button">•••</button></div>
              <div className="filters"><button className={filter === "all" ? "active" : ""} onClick={() => setFilter("all")}>All <b>{todos.length}</b></button><button className={filter === "active" ? "active" : ""} onClick={() => setFilter("active")}>In progress <b>{active}</b></button><button className={filter === "completed" ? "active" : ""} onClick={() => setFilter("completed")}>Completed <b>{completed}</b></button></div>
              <form className="task-form" onSubmit={addTodo}><span>＋</span><input className="task-input" value={draft} onChange={(event) => setDraft(event.target.value)} placeholder="Add a new task..." /><button type="submit">Add task</button></form>
              <div className="task-list">{visibleTodos.length === 0 ? <div className="empty-state"><span>✓</span><strong>Nothing here</strong><small>Enjoy the clear space or add a new task.</small></div> : visibleTodos.map((todo) => <div className={`task-row ${todo.done ? "is-done" : ""}`} key={todo.id}><button className={`check ${todo.done ? "checked" : ""}`} onClick={() => toggle(todo.id)}>{todo.done ? "✓" : ""}</button><div className="task-copy"><strong>{todo.text}</strong><span><i className={`dot ${todo.tag === "Work" ? "violet" : "orange"}`} />{todo.tag}<em className={`priority ${todo.priority}`}>{todo.priority}</em></span></div><button className="delete-task" onClick={() => remove(todo.id)}>×</button></div>)}</div>
              {completed > 0 && <button className="clear-completed" onClick={() => setTodos((current) => current.filter((todo) => !todo.done))}>Clear completed tasks</button>}
            </div>
            <div className="right-column"><div className="progress-panel panel"><div className="panel-heading"><div><h2>Daily progress</h2><p>You're on a roll</p></div><span className="progress-percent">{progress}%</span></div><div className="progress-ring" style={{ background: `conic-gradient(#7568ee ${progress}%, #eeedf7 ${progress}% 100%)` }}><div><strong>{completed}</strong><small>of {todos.length} done</small></div></div><p className="progress-message">{progress >= 50 ? "Great momentum! Keep it up." : "A small step is still progress."}</p><div className="progress-bar"><span style={{ width: `${Math.max(progress, 4)}%` }} /></div></div><div className="tip-panel panel"><span className="tip-icon">✦</span><div><strong>Focus tip</strong><p>Break larger tasks into smaller steps to make progress feel effortless.</p></div><button>→</button></div></div>
          </section>
        </div>
      </main>
    </div>
  );
}

export default App;
