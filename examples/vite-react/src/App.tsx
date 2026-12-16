import { useState } from "react";

function App() {
  const [count, setCount] = useState(0);

  return (
    <main className="shell">
      <section className="card">
        <span className="eyebrow">PRISM + VITE + REACT</span>
        <h1>One React app, two runtimes.</h1>
        <p>
          This is an ordinary Vite React application. Prism loads the same
          production bundle inside an opt-in native WebView.
        </p>
        <div className="actions">
          <button type="button" onClick={() => setCount((value) => value + 1)}>
            Clicked {count} {count === 1 ? "time" : "times"}
          </button>
          <button className="secondary" type="button" onClick={() => setCount(0)}>
            Reset
          </button>
        </div>
      </section>
    </main>
  );
}

export default App;
