export type Json =
  | string
  | number
  | boolean
  | null
  | { [key: string]: Json | undefined }
  | Json[]

export type Database = {
  ops: {
    Tables: {
      [_ in never]: never
    }
    Views: {
      [_ in never]: never
    }
    Functions: {
      access_json: { Args: { p_all: boolean; p_level: string }; Returns: Json }
      access_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      access_set: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      access_term: { Args: { p_member: string }; Returns: number }
      actor_allowed: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      actor_can: {
        Args: { p_actor: string; p_capability: string }
        Returns: boolean
      }
      aikuthon_check: { Args: { p_row: unknown }; Returns: undefined }
      aikuthon_json: { Args: { p_full: boolean; p_id: string }; Returns: Json }
      aikuthon_keys: { Args: never; Returns: string[] }
      aikuthon_set_lists: {
        Args: { p_args: Json; p_id: string }
        Returns: undefined
      }
      aikuthon_shown: { Args: { p_json: Json }; Returns: Json }
      aikuthon_values: { Args: { p_args: Json }; Returns: Json }
      aikuthons_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      aikuthons_apply: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_awards_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      aikuthons_organizers_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_reveal: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_teams: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_teams_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      aikuthons_update: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      arg_bool: { Args: { p_args: Json; p_key: string }; Returns: boolean }
      arg_choice: {
        Args: { p_args: Json; p_choices: Json; p_key: string }
        Returns: string
      }
      arg_date: { Args: { p_args: Json; p_key: string }; Returns: string }
      arg_int: { Args: { p_args: Json; p_key: string }; Returns: number }
      arg_list: { Args: { p_args: Json; p_key: string }; Returns: string[] }
      arg_numbers: { Args: { p_args: Json; p_key: string }; Returns: number[] }
      arg_numeric: { Args: { p_args: Json; p_key: string }; Returns: number }
      arg_teams: { Args: { p_args: Json }; Returns: Json }
      arg_text: { Args: { p_args: Json; p_key: string }; Returns: string }
      arg_url: {
        Args: { p_args: Json; p_key: string; p_relative: boolean }
        Returns: string
      }
      arg_uuid: { Args: { p_args: Json; p_key: string }; Returns: string }
      args: { Args: { p_allowed: string[]; p_args: Json }; Returns: Json }
      ascii_base_name: { Args: { p_name: string }; Returns: string }
      attendance_clear: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      attendance_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      attendance_set: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      attendance_sheet: {
        Args: { p_session: string }
        Returns: {
          expected: boolean
          member_id: string
          reason: string
          status: string
        }[]
      }
      attendance_status_labels: { Args: never; Returns: Json }
      attendance_statuses: { Args: never; Returns: string[] }
      attendance_take: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      begin_write: {
        Args: { p_actor: string; p_summary: string }
        Returns: string
      }
      calendar_address: { Args: { p_key: string }; Returns: Json }
      calendar_link: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      calendar_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      calendar_renew: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      check_member_name: { Args: { p_name: string }; Returns: string }
      day_label: { Args: { p_day: string }; Returns: string }
      days_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      fail: { Args: { p_code: string; p_detail: string }; Returns: undefined }
      fail_text: { Args: { p_code: string; p_detail: string }; Returns: string }
      file_extension: { Args: { p_name: string }; Returns: string }
      find_run: { Args: { p_kind: string; p_season: string }; Returns: string }
      finish_write: { Args: { p_args: Json; p_result: Json }; Returns: Json }
      follow_days: {
        Args: { p_actor: string; p_before: Json; p_generation: number }
        Returns: Json
      }
      follow_position: {
        Args: { p_generation: number; p_member: string; p_title: string }
        Returns: undefined
      }
      generation_positions: { Args: { p_number: number }; Returns: Json }
      generations_add: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      guest_warnings: { Args: { p_names: string[] }; Returns: Json }
      history_clear: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      history_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      history_undo: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      id_list: {
        Args: { p_args: Json; p_many: string; p_one: string }
        Returns: string[]
      }
      insert_values: {
        Args: { p_table: unknown; p_values: Json }
        Returns: string
      }
      is_ob: { Args: { p_grade: string }; Returns: boolean }
      is_upcoming: { Args: { p_number: number }; Returns: boolean }
      juniorthon_application_json: {
        Args: { p_application: unknown }
        Returns: Json
      }
      juniorthon_draft: { Args: { p_aikuthon: string }; Returns: Json }
      juniorthon_json: { Args: { p_aikuthon: string }; Returns: Json }
      juniorthon_of: {
        Args: { p_ref: string }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "aikuthons"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      juniorthon_size_warning: { Args: { p_aikuthon: string }; Returns: string }
      juniorthon_teams_json: { Args: { p_aikuthon: string }; Returns: Json }
      keep_tracks: { Args: { p_run: string }; Returns: undefined }
      list_distinct: { Args: { p_items: string[] }; Returns: string[] }
      meeting_json: {
        Args: { p_kind: string; p_vacation: boolean }
        Returns: Json
      }
      member_brief: { Args: { p_member: string }; Returns: Json }
      member_conflicts: {
        Args: { p_members: string[] }
        Returns: {
          member_id: string
          said: string
        }[]
      }
      member_or_null: { Args: { p_ref: string }; Returns: string }
      member_selector_keys: { Args: never; Returns: string[] }
      member_state: { Args: { p_member: string }; Returns: Json }
      members_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_find: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_json: { Args: { p_members: string[] }; Returns: Json }
      members_remove: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_roster: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_update: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      name_list: { Args: { p_members: string[] }; Returns: string }
      news_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      news_at_venue: {
        Args: { p_names: string[]; p_venue: string }
        Returns: boolean
      }
      news_change: {
        Args: { p_actor: string; p_area: string; p_args: Json; p_key: string }
        Returns: Json
      }
      news_delete: {
        Args: { p_actor: string; p_area: string; p_args: Json }
        Returns: Json
      }
      news_find: { Args: { p_area: string; p_args: Json }; Returns: string[] }
      news_insert: {
        Args: { p_actor: string; p_area: string; p_args: Json; p_key: string }
        Returns: Json
      }
      news_json: { Args: { p_id: string }; Returns: Json }
      news_link: {
        Args: { p_args: Json; p_host: string; p_key: string }
        Returns: string
      }
      news_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      news_page: { Args: { p_area: string; p_args: Json }; Returns: Json }
      news_people: { Args: { p_args: Json }; Returns: Json }
      news_people_set: {
        Args: { p_news: string; p_people: Json }
        Returns: undefined
      }
      news_published: { Args: { p_args: Json }; Returns: Json }
      news_remove: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      news_update: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      news_values: { Args: { p_args: Json }; Returns: Json }
      next_talk_place: { Args: { p_session: string }; Returns: number }
      number_by_day: { Args: { p_run: string }; Returns: undefined }
      overview_stats: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      own_access: { Args: { p_actor: string; p_before: string }; Returns: Json }
      people_list: {
        Args: { p_guests?: string[]; p_refs: string[] }
        Returns: Json
      }
      person_ref: {
        Args: { p_member: string; p_name: string }
        Returns: string
      }
      personal_areas: { Args: never; Returns: string[] }
      points_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      points_at_risk: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      points_period: {
        Args: { p_season: unknown }
        Returns: Record<string, unknown>
      }
      points_remove: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      points_reset: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      points_rules: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      points_summary: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      position_json: {
        Args: { p_number: number; p_title: string }
        Returns: Json
      }
      position_label: {
        Args: { p_number: number; p_title: string }
        Returns: string
      }
      position_named: {
        Args: { p_args: Json }
        Returns: Record<string, unknown>
      }
      position_title_codes: { Args: never; Returns: Json }
      position_titles: { Args: never; Returns: string[] }
      positions_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      positions_of: { Args: { p_member: string }; Returns: Json }
      positions_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      positions_set: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      presenter_talk: {
        Args: {
          p_number: number
          p_number_key: string
          p_ref: string
          p_run: string
        }
        Returns: string
      }
      project_award: {
        Args: { p_args: Json; p_project: string; p_season: string }
        Returns: number
      }
      project_files: { Args: { p_project: string }; Returns: number }
      project_files_json: { Args: { p_project: string }; Returns: Json }
      project_json: { Args: { p_project: string }; Returns: Json }
      project_leads_set: {
        Args: { p_project: string; p_refs: string[] }
        Returns: undefined
      }
      project_link: { Args: { p_args: Json }; Returns: string }
      project_people_add: {
        Args: { p_guests: string[]; p_members: string[]; p_project: string }
        Returns: string[]
      }
      project_people_remove: {
        Args: { p_project: string; p_refs: string[] }
        Returns: undefined
      }
      project_person_is: {
        Args: { p_ref: string; p_row: unknown }
        Returns: boolean
      }
      project_tag_names: { Args: { p_project: string }; Returns: string[] }
      projects_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      projects_files_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      projects_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      projects_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      projects_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      projects_update: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      public_areas: { Args: never; Returns: string[] }
      publications_add: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      publications_list: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      publications_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      publications_stats: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      publications_update: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      recruitment_check: { Args: { p_row: unknown }; Returns: undefined }
      recruitment_current: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      recruitment_json: { Args: { p_id: string }; Returns: Json }
      recruitment_values: { Args: { p_args: Json }; Returns: Json }
      recruitments_add: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      recruitments_list: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      recruitments_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      recruitments_update: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      require: {
        Args: { p_actor: string; p_capability: string }
        Returns: undefined
      }
      require_attendance_kind: {
        Args: { p_sessions: string[] }
        Returns: undefined
      }
      resolve_aikuthon: { Args: { p_ref: string }; Returns: string }
      resolve_attendance_status: { Args: { p_ref: string }; Returns: string }
      resolve_generation: {
        Args: { p_number: number }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "generations"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      resolve_grade: { Args: { p_ref: string }; Returns: string }
      resolve_kind: { Args: { p_ref: string }; Returns: string }
      resolve_member: {
        Args: { p_generation?: number; p_ref: string }
        Returns: string
      }
      resolve_member_ref: {
        Args: { p_generation: number; p_ref: string }
        Returns: string
      }
      resolve_people: {
        Args: { p_guests: string[]; p_members: string[] }
        Returns: {
          on_roster: boolean
          person: string
          person_name: string
          place: number
        }[]
      }
      resolve_program: { Args: { p_ref: string }; Returns: string }
      resolve_recruitment: {
        Args: { p_generation: number }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "recruitments"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      resolve_rule: {
        Args: { p_ref: string }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "point_rules"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      resolve_season: {
        Args: { p_name: string }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "seasons"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      resolve_signup: {
        Args: { p_ref: string }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "member_signup_requests"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      resolve_tag: {
        Args: { p_ref: string }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "tags"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      resolve_tag_names: { Args: { p_names: string[] }; Returns: string[] }
      resolve_title: { Args: { p_ref: string }; Returns: string }
      resolve_track: {
        Args: { p_ref: string; p_session: unknown }
        Returns: string
      }
      retake_threshold: { Args: never; Returns: number }
      right_terms: { Args: { p_member: string }; Returns: number[] }
      roots_transfer: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      roster_areas: { Args: never; Returns: string[] }
      run_steps: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      run_tracks_label: { Args: { p_run: string }; Returns: string }
      schedule_args: { Args: { p_args: Json }; Returns: Json }
      schedule_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      schedule_kind: {
        Args: { p_args: Json }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "session_kinds"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      schedule_line: { Args: { p_session: string }; Returns: string }
      schedule_lines: { Args: { p_run: string }; Returns: Json }
      schedule_meetings_get: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      schedule_meetings_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      schedule_rows: { Args: { p_run: string }; Returns: Json }
      schedule_set: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      seasons_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      seasons_resolve: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      select_members: { Args: { p_args: Json }; Returns: string[] }
      select_sessions: { Args: { p_args: Json }; Returns: string[] }
      session_brief: { Args: { p_session: string }; Returns: Json }
      session_kinds_list: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      session_selector_keys: { Args: never; Returns: string[] }
      sessions_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      sessions_json: { Args: { p_sessions: string[] }; Returns: Json }
      sessions_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      sessions_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      sessions_update: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      signup_json: { Args: { p_request: unknown }; Returns: Json }
      signups_approve: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      signups_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      signups_reject: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      tags_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      tags_merge: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      tags_remove: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      tags_rename: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      take_warnings: { Args: never; Returns: Json }
      talk_contents: { Args: { p_talk: string }; Returns: string }
      talk_files_json: { Args: { p_talk: string }; Returns: Json }
      talk_json: { Args: { p_talk: string }; Returns: Json }
      talk_keywords: {
        Args: { p_args: Json; p_key: string }
        Returns: string[]
      }
      talk_label: { Args: { p_talk: string }; Returns: string }
      talk_session: {
        Args: { p_args: Json }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "activity_sessions"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      talk_session_json: { Args: { p_session: string }; Returns: Json }
      talk_title: { Args: { p_args: Json }; Returns: string }
      talks_add: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      talks_files_add: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      talks_files_remove: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      talks_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      talks_move: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      talks_remove: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      talks_update: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      term_label: { Args: { p_code: string; p_kind: string }; Returns: string }
      term_state: {
        Args: { p_actor: string; p_generation: number }
        Returns: Json
      }
      terms: {
        Args: never
        Returns: {
          code: string
          kind: string
          label: string
        }[]
      }
      title_code: { Args: { p_title: string }; Returns: string }
      title_level: { Args: { p_title: string }; Returns: string }
      today: { Args: never; Returns: string }
      todo_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      transition_active_ob_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      transition_draft: {
        Args: { p_kind: string; p_number: number }
        Returns: string[]
      }
      transition_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      transition_hold: {
        Args: { p_number: number }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "transitions"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      transition_json: { Args: { p_number: number }; Returns: Json }
      transition_leaving: { Args: { p_number: number }; Returns: string[] }
      transition_members_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      transition_number: { Args: never; Returns: number }
      transition_open: { Args: never; Returns: number }
      transition_pending: {
        Args: { p_number: number }
        Returns: {
          label: string
          place: number
          step: string
        }[]
      }
      transition_run: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      transition_season: {
        Args: { p_number: number }
        Returns: Record<string, unknown>
      }
      transition_sessions_set: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      transition_term: {
        Args: { p_number: number }
        Returns: Record<string, unknown>
      }
      upcoming_round: {
        Args: { p_number: number }
        Returns: unknown
        SetofOptions: {
          from: "*"
          to: "recruitments"
          isOneToOne: true
          isSetofReturn: false
        }
      }
      update_values: {
        Args: { p_id: string; p_table: unknown; p_values: Json }
        Returns: Json
      }
      upload_extensions: { Args: { p_kind: string }; Returns: string[] }
      upload_items: {
        Args: {
          p_args: Json
          p_entity: string
          p_key: string
          p_kind: string
          p_many: boolean
          p_scope: string
        }
        Returns: Json
      }
      upload_key: {
        Args: { p_entity: string; p_name: string; p_scope: string }
        Returns: string
      }
      vacancies: { Args: never; Returns: string[] }
      warn: { Args: { p_text: string }; Returns: undefined }
      watch: {
        Args: { p_actor: string; p_members: string[]; p_new?: boolean }
        Returns: undefined
      }
      weekdays: { Args: never; Returns: string[] }
    }
    Enums: {
      [_ in never]: never
    }
    CompositeTypes: {
      [_ in never]: never
    }
  }
}

type DatabaseWithoutInternals = Omit<Database, "__InternalSupabase">

type DefaultSchema = DatabaseWithoutInternals[Extract<keyof Database, "public">]

export type Tables<
  DefaultSchemaTableNameOrOptions extends
    | keyof (DefaultSchema["Tables"] & DefaultSchema["Views"])
    | { schema: keyof DatabaseWithoutInternals },
  TableName extends (DefaultSchemaTableNameOrOptions extends {
    schema: keyof DatabaseWithoutInternals
  }
    ? keyof (DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Tables"] &
        DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Views"])
    : never) = never,
> = DefaultSchemaTableNameOrOptions extends {
  schema: keyof DatabaseWithoutInternals
}
  ? (DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Tables"] &
      DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Views"])[TableName] extends {
      Row: infer R
    }
    ? R
    : never
  : DefaultSchemaTableNameOrOptions extends keyof (DefaultSchema["Tables"] &
        DefaultSchema["Views"])
    ? (DefaultSchema["Tables"] &
        DefaultSchema["Views"])[DefaultSchemaTableNameOrOptions] extends {
        Row: infer R
      }
      ? R
      : never
    : never

export type TablesInsert<
  DefaultSchemaTableNameOrOptions extends
    | keyof DefaultSchema["Tables"]
    | { schema: keyof DatabaseWithoutInternals },
  TableName extends (DefaultSchemaTableNameOrOptions extends {
    schema: keyof DatabaseWithoutInternals
  }
    ? keyof DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Tables"]
    : never) = never,
> = DefaultSchemaTableNameOrOptions extends {
  schema: keyof DatabaseWithoutInternals
}
  ? DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Tables"][TableName] extends {
      Insert: infer I
    }
    ? I
    : never
  : DefaultSchemaTableNameOrOptions extends keyof DefaultSchema["Tables"]
    ? DefaultSchema["Tables"][DefaultSchemaTableNameOrOptions] extends {
        Insert: infer I
      }
      ? I
      : never
    : never

export type TablesUpdate<
  DefaultSchemaTableNameOrOptions extends
    | keyof DefaultSchema["Tables"]
    | { schema: keyof DatabaseWithoutInternals },
  TableName extends (DefaultSchemaTableNameOrOptions extends {
    schema: keyof DatabaseWithoutInternals
  }
    ? keyof DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Tables"]
    : never) = never,
> = DefaultSchemaTableNameOrOptions extends {
  schema: keyof DatabaseWithoutInternals
}
  ? DatabaseWithoutInternals[DefaultSchemaTableNameOrOptions["schema"]]["Tables"][TableName] extends {
      Update: infer U
    }
    ? U
    : never
  : DefaultSchemaTableNameOrOptions extends keyof DefaultSchema["Tables"]
    ? DefaultSchema["Tables"][DefaultSchemaTableNameOrOptions] extends {
        Update: infer U
      }
      ? U
      : never
    : never

export type Enums<
  DefaultSchemaEnumNameOrOptions extends
    | keyof DefaultSchema["Enums"]
    | { schema: keyof DatabaseWithoutInternals },
  EnumName extends (DefaultSchemaEnumNameOrOptions extends {
    schema: keyof DatabaseWithoutInternals
  }
    ? keyof DatabaseWithoutInternals[DefaultSchemaEnumNameOrOptions["schema"]]["Enums"]
    : never) = never,
> = DefaultSchemaEnumNameOrOptions extends {
  schema: keyof DatabaseWithoutInternals
}
  ? DatabaseWithoutInternals[DefaultSchemaEnumNameOrOptions["schema"]]["Enums"][EnumName]
  : DefaultSchemaEnumNameOrOptions extends keyof DefaultSchema["Enums"]
    ? DefaultSchema["Enums"][DefaultSchemaEnumNameOrOptions]
    : never

export type CompositeTypes<
  PublicCompositeTypeNameOrOptions extends
    | keyof DefaultSchema["CompositeTypes"]
    | { schema: keyof DatabaseWithoutInternals },
  CompositeTypeName extends (PublicCompositeTypeNameOrOptions extends {
    schema: keyof DatabaseWithoutInternals
  }
    ? keyof DatabaseWithoutInternals[PublicCompositeTypeNameOrOptions["schema"]]["CompositeTypes"]
    : never) = never,
> = PublicCompositeTypeNameOrOptions extends {
  schema: keyof DatabaseWithoutInternals
}
  ? DatabaseWithoutInternals[PublicCompositeTypeNameOrOptions["schema"]]["CompositeTypes"][CompositeTypeName]
  : PublicCompositeTypeNameOrOptions extends keyof DefaultSchema["CompositeTypes"]
    ? DefaultSchema["CompositeTypes"][PublicCompositeTypeNameOrOptions]
    : never

export const Constants = {
  ops: {
    Enums: {},
  },
} as const

