with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Flame;

procedure Cj_Detonation_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Combustion;

   --  Rows, bound k * eps * scale and error names are those of
   --  tests/cjdetonation.rs; the files are read in place.
   generic
      type Real is digits <>;
   procedure Replay_Cj (File_Name : String);

   procedure Replay_Cj (File_Name : String) is
      package D is new Numerics (Real);
      procedure Bounds (S : D.Thermo'Class; Lo, Hi : out Real);
      procedure Bounds (S : D.Thermo'Class; Lo, Hi : out Real) is
         pragma Unreferenced (S);
      begin
         Lo := 0.0;
         Hi := 0.0;
      end Bounds;
      function H
        (Sp : D.Thermo_Array; N : D.Real_Array; T : Real; Value : out Real)
         return Status;
      function H
        (Sp : D.Thermo_Array; N : D.Real_Array; T : Real; Value : out Real)
         return Status
      is
         pragma Unreferenced (Sp, N, T);
      begin
         Value := 0.0;
         return (Success, 0, 0, "", "");
      end H;
      package FL is new Ricemath_Combustion_Flame (Real, D, Bounds, H);
      Table  : constant Fixture_Table := Read (File_Name);
      Values : Natural := 0;
      Errors : Natural := 0;
   begin
      for Row of Table.Rows loop
         declare
            function Text (Name : String) return String
            is (Field (Table, Row, Name));
            Parts : constant Fields := Split (Text ("inputs"), ';');
            function Input (K : Positive) return Real
            is (Real (Number (Split (Parts (K), '=') (2))));
            V     : FL.CJ_Values;
            S     : constant Status :=
              FL.CJ_Detonation (Input (1), Input (2), V);
         begin
            if Text ("error") /= "-" then
               Assert
                 (S.Kind = Invalid_Input
                  and then "InvalidInput:" & S.Name = Text ("error"),
                  Text ("case"));
               Errors := Errors + 1;
            else
               declare
                  Idx   : constant String := Text ("index");
                  Y     : constant Real :=
                    (if Idx = "m"
                     then V.Mach
                     elsif Idx = "p"
                     then V.P_Ratio
                     elsif Idx = "rho"
                     then V.Rho_Ratio
                     else V.T_Ratio);
                  O     : constant Long_Float := Number (Text ("o"));
                  Bound : constant Long_Float :=
                    Number (Text ("k"))
                    * Long_Float (Real'Epsilon)
                    * Number (Text ("scale"));
               begin
                  Assert (S.Kind = Success, Text ("case"));
                  Assert
                    (abs (Long_Float (Y) - O) <= Bound,
                     Text ("case") & " " & Idx & Y'Image);
                  Values := Values + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Values = 72 and then Errors = 4, "cj_detonation row counts");
   end Replay_Cj;

   procedure Replay_F64 is new Replay_Cj (Long_Float);
   procedure Replay_F32 is new Replay_Cj (Float);

   --  The checks in order, as in input_checks_in_order of the Rust test.
   procedure Bad_Inputs;
   procedure Bad_Inputs is
      package D is new Numerics (Long_Float);
      procedure Bounds (S : D.Thermo'Class; Lo, Hi : out Long_Float);
      procedure Bounds (S : D.Thermo'Class; Lo, Hi : out Long_Float) is
         pragma Unreferenced (S);
      begin
         Lo := 0.0;
         Hi := 0.0;
      end Bounds;
      function H
        (Sp    : D.Thermo_Array;
         N     : D.Real_Array;
         T     : Long_Float;
         Value : out Long_Float) return Status;
      function H
        (Sp    : D.Thermo_Array;
         N     : D.Real_Array;
         T     : Long_Float;
         Value : out Long_Float) return Status
      is
         pragma Unreferenced (Sp, N, T);
      begin
         Value := 0.0;
         return (Success, 0, 0, "", "");
      end H;
      package FL is new Ricemath_Combustion_Flame (Long_Float, D, Bounds, H);
      use type FL.CJ_Values;
      Nan : constant Long_Float := Number ("nan");
      V   : FL.CJ_Values;
      procedure Check_Error (S : Status; Name, Message : String);
      procedure Check_Error (S : Status; Name, Message : String) is
      begin
         Assert (S.Kind = Invalid_Input and then S.Name = Name, Message);
      end Check_Error;
   begin
      Check_Error (FL.CJ_Detonation (Nan, Nan, V), "gamma", "gamma first");
      Check_Error (FL.CJ_Detonation (1.0, -1.0, V), "gamma", "gamma 1");
      Check_Error (FL.CJ_Detonation (1.4, Nan, V), "q_rt", "q_rt nan");
      declare
         S : constant Status := FL.CJ_Detonation (1.4, 0.0, V);
      begin
         Assert
           (S.Kind = Success
            and then V
                     = (Mach      => 1.0,
                        P_Ratio   => 1.0,
                        Rho_Ratio => 1.0,
                        T_Ratio   => 1.0),
            "zero heat gives ones");
      end;
   end Bad_Inputs;
begin
   Replay_F64 ("tests/data/cjdetonation.tsv");
   Replay_F32 ("tests/data/cjdetonation_f32.tsv");
   Bad_Inputs;
end Cj_Detonation_Tests;
