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
      actor_allowed: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      actor_can: {
        Args: { p_actor: string; p_capability: string }
        Returns: boolean
      }
      arg_bool: { Args: { p_args: Json; p_key: string }; Returns: boolean }
      arg_int: { Args: { p_args: Json; p_key: string }; Returns: number }
      arg_numeric: { Args: { p_args: Json; p_key: string }; Returns: number }
      arg_text: { Args: { p_args: Json; p_key: string }; Returns: string }
      arg_uuid: { Args: { p_args: Json; p_key: string }; Returns: string }
      args: { Args: { p_allowed: string[]; p_args: Json }; Returns: Json }
      attendance_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      fail: { Args: { p_code: string; p_detail: string }; Returns: undefined }
      history_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      is_ob: { Args: { p_grade: string }; Returns: boolean }
      member_brief: { Args: { p_member: string }; Returns: Json }
      members_find: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      members_roster: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      personal_areas: { Args: never; Returns: string[] }
      points_at_risk: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      points_period: {
        Args: { p_season: unknown }
        Returns: Record<string, unknown>
      }
      points_summary: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      projects_get: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      projects_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      public_areas: { Args: never; Returns: string[] }
      recruitment_current: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      require: {
        Args: { p_actor: string; p_capability: string }
        Returns: undefined
      }
      resolve_kind: { Args: { p_ref: string }; Returns: string }
      resolve_member: {
        Args: { p_generation?: number; p_ref: string }
        Returns: string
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
      retake_threshold: { Args: never; Returns: number }
      roster_areas: { Args: never; Returns: string[] }
      seasons_resolve: {
        Args: { p_actor: string; p_args: Json }
        Returns: Json
      }
      sessions_list: { Args: { p_actor: string; p_args: Json }; Returns: Json }
      today: { Args: never; Returns: string }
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

