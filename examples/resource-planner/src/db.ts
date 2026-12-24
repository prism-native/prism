/// <reference path="../../../prism.d.ts" />

export type TaskPriority = "high" | "medium" | "low";
export type TaskStatus = "todo" | "in_progress" | "done";

export interface Resource {
  id: number;
  name: string;
  role: string;
  capacityHours: number;
  hourlyRate: number;
  color: string;
  available: boolean;
}

export interface Task {
  id: number;
  title: string;
  project: string;
  priority: TaskPriority;
  status: TaskStatus;
  estimatedHours: number;
}

export interface Assignment {
  id: number;
  taskId: number;
  resourceId: number;
  allocatedHours: number;
  resourceName: string;
  resourceRole: string;
  resourceColor: string;
  taskTitle: string;
}

export interface ResourceUtilization extends Resource {
  allocatedHours: number;
  utilizationPct: number;
  taskCount: number;
}

type PrismDbHandle = ReturnType<typeof prism.db.open>;
let db: PrismDbHandle | null = null;

function getDb(): PrismDbHandle {
  if (!db) {
    throw new Error("Database not initialized. Call initDb() first.");
  }
  return db;
}

export function initDb(dbPath?: string): void {
  if (db) return;
  const resolvedPath =
    dbPath || prism.path.join(prism.path.appData(), "prism-resource-planner.db");
  db = prism.db.open(resolvedPath);

  db.execute(`
    CREATE TABLE IF NOT EXISTS resources (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      name TEXT NOT NULL,
      role TEXT NOT NULL,
      capacity_hours REAL NOT NULL DEFAULT 40,
      hourly_rate REAL NOT NULL DEFAULT 85,
      color TEXT NOT NULL DEFAULT '#38bdf8',
      available INTEGER NOT NULL DEFAULT 1
    )
  `);

  db.execute(`
    CREATE TABLE IF NOT EXISTS tasks (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      title TEXT NOT NULL,
      project TEXT NOT NULL,
      priority TEXT NOT NULL DEFAULT 'medium',
      status TEXT NOT NULL DEFAULT 'todo',
      estimated_hours REAL NOT NULL DEFAULT 8
    )
  `);

  db.execute(`
    CREATE TABLE IF NOT EXISTS assignments (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      task_id INTEGER NOT NULL,
      resource_id INTEGER NOT NULL,
      allocated_hours REAL NOT NULL DEFAULT 4,
      UNIQUE(task_id, resource_id)
    )
  `);

  const countRows = db.query("SELECT COUNT(*) AS cnt FROM resources");
  const count = Number(countRows[0]?.cnt || 0);
  if (count === 0) {
    seedDemoData(db);
  }
}

export function resetDemoData(): void {
  const conn = getDb();
  conn.execute("DELETE FROM assignments");
  conn.execute("DELETE FROM tasks");
  conn.execute("DELETE FROM resources");
  seedDemoData(conn);
}

function seedDemoData(conn: PrismDbHandle): void {
  const starterResources: Array<[string, string, number, number, string]> = [
    ["Maya Lin", "Systems Architect", 40, 125, "#38bdf8"],
    ["Devon Brooks", "GPU / Rust Engineer", 40, 115, "#a78bfa"],
    ["Elena Rostova", "Product Designer", 32, 95, "#34d399"],
    ["Tariq Hassan", "QA & Automation", 40, 80, "#fbbf24"],
    ["Render Node A", "Build Cluster", 60, 25, "#f472b6"],
  ];
  for (const [name, role, cap, rate, color] of starterResources) {
    conn.execute(
      "INSERT INTO resources (name, role, capacity_hours, hourly_rate, color, available) VALUES (?1, ?2, ?3, ?4, ?5, 1)",
      [name, role, cap, rate, color]
    );
  }

  const starterTasks: Array<[string, string, TaskPriority, TaskStatus, number]> = [
    ["GPU SDF Text Clipping Pass", "Core Runtime", "high", "in_progress", 24],
    ["NSIS Multi-Target Installer", "Release CLI", "high", "in_progress", 16],
    ["Resource Capacity Dashboard UI", "Planner App", "medium", "todo", 18],
    ["Headless CI Smoke Matrix", "QA Pipeline", "medium", "todo", 14],
    ["SQLite Migration Benchmark", "Storage", "low", "done", 10],
  ];
  for (const [title, project, priority, status, est] of starterTasks) {
    conn.execute(
      "INSERT INTO tasks (title, project, priority, status, estimated_hours) VALUES (?1, ?2, ?3, ?4, ?5)",
      [title, project, priority, status, est]
    );
  }

  const resRows = conn.query("SELECT id, name FROM resources ORDER BY id ASC");
  const taskRows = conn.query("SELECT id, title FROM tasks ORDER BY id ASC");
  const rId = (idx: number) => Number(resRows[idx]?.id || 0);
  const tId = (idx: number) => Number(taskRows[idx]?.id || 0);

  const starterLinks: Array<[number, number, number]> = [
    [tId(0), rId(1), 18],
    [tId(0), rId(0), 6],
    [tId(1), rId(0), 12],
    [tId(1), rId(4), 10],
    [tId(2), rId(2), 14],
    [tId(3), rId(3), 14],
    [tId(4), rId(3), 10],
  ];
  for (const [tid, rid, hrs] of starterLinks) {
    if (tid > 0 && rid > 0) {
      conn.execute(
        "INSERT OR IGNORE INTO assignments (task_id, resource_id, allocated_hours) VALUES (?1, ?2, ?3)",
        [tid, rid, hrs]
      );
    }
  }
}

export function listResources(): ResourceUtilization[] {
  const conn = getDb();
  const rows = conn.query(`
    SELECT
      r.id,
      r.name,
      r.role,
      r.capacity_hours,
      r.hourly_rate,
      r.color,
      r.available,
      COALESCE(SUM(a.allocated_hours), 0) AS allocated_hours,
      COUNT(a.id) AS task_count
    FROM resources r
    LEFT JOIN assignments a ON a.resource_id = r.id
    GROUP BY r.id
    ORDER BY r.id ASC
  `);

  return rows.map((row) => {
    const cap = Math.max(1, Number(row.capacity_hours || 40));
    const allocated = Number(row.allocated_hours || 0);
    return {
      id: Number(row.id),
      name: String(row.name),
      role: String(row.role),
      capacityHours: cap,
      hourlyRate: Number(row.hourly_rate || 0),
      color: String(row.color || "#38bdf8"),
      available: Number(row.available) !== 0,
      allocatedHours: allocated,
      utilizationPct: Math.round((allocated / cap) * 100),
      taskCount: Number(row.task_count || 0),
    };
  });
}

export function listTasks(statusFilter: string = "all", query: string = ""): Task[] {
  const conn = getDb();
  const rows = conn.query(
    "SELECT id, title, project, priority, status, estimated_hours FROM tasks ORDER BY id DESC"
  );
  const q = query.trim().toLowerCase();
  return rows
    .map((row) => ({
      id: Number(row.id),
      title: String(row.title),
      project: String(row.project),
      priority: String(row.priority) as TaskPriority,
      status: String(row.status) as TaskStatus,
      estimatedHours: Number(row.estimated_hours || 0),
    }))
    .filter((t) => {
      if (statusFilter !== "all" && t.status !== statusFilter) return false;
      if (q && !t.title.toLowerCase().includes(q) && !t.project.toLowerCase().includes(q)) {
        return false;
      }
      return true;
    });
}

export function listAssignmentsForTask(taskId: number): Assignment[] {
  const conn = getDb();
  const rows = conn.query(
    `
    SELECT
      a.id,
      a.task_id,
      a.resource_id,
      a.allocated_hours,
      r.name AS resource_name,
      r.role AS resource_role,
      r.color AS resource_color,
      t.title AS task_title
    FROM assignments a
    JOIN resources r ON r.id = a.resource_id
    JOIN tasks t ON t.id = a.task_id
    WHERE a.task_id = ?1
    ORDER BY a.id ASC
    `,
    [taskId]
  );
  return rows.map(mapAssignment);
}

export function listAllAssignments(): Assignment[] {
  const conn = getDb();
  const rows = conn.query(`
    SELECT
      a.id,
      a.task_id,
      a.resource_id,
      a.allocated_hours,
      r.name AS resource_name,
      r.role AS resource_role,
      r.color AS resource_color,
      t.title AS task_title
    FROM assignments a
    JOIN resources r ON r.id = a.resource_id
    JOIN tasks t ON t.id = a.task_id
    ORDER BY a.task_id DESC, a.id ASC
  `);
  return rows.map(mapAssignment);
}

function mapAssignment(row: Record<string, unknown>): Assignment {
  return {
    id: Number(row.id),
    taskId: Number(row.task_id),
    resourceId: Number(row.resource_id),
    allocatedHours: Number(row.allocated_hours || 0),
    resourceName: String(row.resource_name),
    resourceRole: String(row.resource_role),
    resourceColor: String(row.resource_color || "#38bdf8"),
    taskTitle: String(row.task_title),
  };
}

export function createResource(
  name: string,
  role: string,
  capacityHours: number,
  hourlyRate: number,
  color = "#38bdf8"
): number {
  const conn = getDb();
  conn.execute(
    "INSERT INTO resources (name, role, capacity_hours, hourly_rate, color, available) VALUES (?1, ?2, ?3, ?4, ?5, 1)",
    [name.trim(), role.trim(), Math.max(1, capacityHours), Math.max(0, hourlyRate), color]
  );
  const rows = conn.query("SELECT last_insert_rowid() AS id");
  return Number(rows[0]?.id || 0);
}

export function toggleResourceAvailability(resourceId: number, available: boolean): void {
  getDb().execute("UPDATE resources SET available = ?1 WHERE id = ?2", [
    available ? 1 : 0,
    resourceId,
  ]);
}

export function deleteResource(resourceId: number): void {
  const conn = getDb();
  conn.execute("DELETE FROM assignments WHERE resource_id = ?1", [resourceId]);
  conn.execute("DELETE FROM resources WHERE id = ?1", [resourceId]);
}

export function createTask(
  title: string,
  project: string,
  priority: TaskPriority,
  estimatedHours: number
): number {
  const conn = getDb();
  conn.execute(
    "INSERT INTO tasks (title, project, priority, status, estimated_hours) VALUES (?1, ?2, ?3, 'todo', ?4)",
    [title.trim(), project.trim() || "General", priority, Math.max(1, estimatedHours)]
  );
  const rows = conn.query("SELECT last_insert_rowid() AS id");
  return Number(rows[0]?.id || 0);
}

export function updateTaskStatus(taskId: number, status: TaskStatus): void {
  getDb().execute("UPDATE tasks SET status = ?1 WHERE id = ?2", [status, taskId]);
}

export function deleteTask(taskId: number): void {
  const conn = getDb();
  conn.execute("DELETE FROM assignments WHERE task_id = ?1", [taskId]);
  conn.execute("DELETE FROM tasks WHERE id = ?1", [taskId]);
}

export function assignResourceToTask(
  taskId: number,
  resourceId: number,
  hours: number
): void {
  const cleanHours = Math.max(1, hours);
  const conn = getDb();
  conn.execute(
    `
    INSERT INTO assignments (task_id, resource_id, allocated_hours)
    VALUES (?1, ?2, ?3)
    ON CONFLICT(task_id, resource_id) DO UPDATE SET allocated_hours = allocated_hours + ?3
    `,
    [taskId, resourceId, cleanHours]
  );
}

export function setAssignmentHours(assignmentId: number, hours: number): void {
  if (hours <= 0) {
    getDb().execute("DELETE FROM assignments WHERE id = ?1", [assignmentId]);
  } else {
    getDb().execute("UPDATE assignments SET allocated_hours = ?1 WHERE id = ?2", [
      hours,
      assignmentId,
    ]);
  }
}

export function unassignResource(assignmentId: number): void {
  getDb().execute("DELETE FROM assignments WHERE id = ?1", [assignmentId]);
}

export function exportScheduleCsv(): string {
  const assignments = listAllAssignments();
  const lines = ["Task,Resource,Role,AllocatedHours"];
  for (const a of assignments) {
    const esc = (v: string) => `"${v.replace(/"/g, '""')}"`;
    lines.push(
      [esc(a.taskTitle), esc(a.resourceName), esc(a.resourceRole), String(a.allocatedHours)].join(",")
    );
  }
  return lines.join("\n");
}
