import { defineCatalog } from "./define-op";
import { accessOps } from "./ops/access";
import { attendanceOps } from "./ops/attendance";
import { calendarWriteOps } from "./ops/calendar-writes";
import { contentWriteOps } from "./ops/content-writes";
import { daysOps } from "./ops/days";
import { historyOps } from "./ops/history";
import { meOps } from "./ops/me";
import { membersOps } from "./ops/members";
import { pointsOps } from "./ops/points";
import { projectsOps } from "./ops/projects";
import { publicationsOps } from "./ops/publications";
import { overviewOps } from "./ops/overview";
import { recruitmentOps } from "./ops/recruitment";
import { rosterWriteOps } from "./ops/roster-writes";
import { scheduleOps } from "./ops/schedule";
import { seasonsOps } from "./ops/seasons";
import { sessionsOps } from "./ops/sessions";
import { signupOps } from "./ops/signups";
import { siteWriteOps } from "./ops/site-writes";
import { transitionOps } from "./ops/transition";

/**
 * Every operation an agent or the aiku command can run, one file per area under
 * ops/. Each has one function in aiku-page's ops schema with the same name as its
 * tool (members_find), which checks the actor's permission again and answers in
 * JSON.
 */
export const catalog = defineCatalog([
  ...seasonsOps,
  ...meOps,
  ...membersOps,
  ...rosterWriteOps,
  ...signupOps,
  ...accessOps,
  ...sessionsOps,
  ...calendarWriteOps,
  ...scheduleOps,
  ...attendanceOps,
  ...pointsOps,
  ...contentWriteOps,
  ...projectsOps,
  ...overviewOps,
  ...recruitmentOps,
  ...daysOps,
  ...transitionOps,
  ...publicationsOps,
  ...siteWriteOps,
  ...historyOps,
]);
