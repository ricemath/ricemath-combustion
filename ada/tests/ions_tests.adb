with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Equilibrium_Ions;
with Ricemath_Combustion_Floats;

package body Ions_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Combustion;
   package D is new Numerics (Long_Float);
   use D;
   package F is new Ricemath_Combustion_Floats (Long_Float);
   type Constant_Species is new Thermo with record
      G : Long_Float;
   end record;
   procedure Bounds (S : Thermo'Class; Lo, Hi : out Long_Float);
   procedure Bounds (S : Thermo'Class; Lo, Hi : out Long_Float) is
      pragma Unreferenced (S);
   begin
      Lo := 200.0;
      Hi := 6000.0;
   end Bounds;
   function Gibbs
     (S : Thermo'Class; T : Long_Float; V : out Long_Float) return Status;
   function Gibbs
     (S : Thermo'Class; T : Long_Float; V : out Long_Float) return Status
   is
      pragma Unreferenced (T);
   begin
      V := Constant_Species (S).G;
      return (Success, 0, 0, "", "");
   end Gibbs;
   package I is new
     Ricemath_Combustion_Equilibrium_Ions (Long_Float, D, Bounds, Gibbs);
   Formula : aliased constant Real_Array := [1.0, 1.0, 0.0];
   Charges : constant Real_Array := [0.0, 1.0, -1.0];

   procedure Replay_Row (Table : Fixture_Table; Row : Fields);
   procedure Replay_Row (Table : Fixture_Table; Row : Fields) is
      Neutral  : aliased Constant_Species := (G => 0.0);
      Ion      : aliased Constant_Species :=
        (G => Number (Field (Table, Row, "gi")));
      Electron : aliased Constant_Species :=
        (G => Number (Field (Table, Row, "ge")));
      Sp       : aliased constant Thermo_Array :=
        [Neutral'Unchecked_Access,
         Ion'Unchecked_Access,
         Electron'Unchecked_Access];
      B        : aliased constant Real_Array :=
        [Number (Field (Table, Row, "b"))];
      S        : constant D.System :=
        (Sp'Unchecked_Access, Formula'Unchecked_Access, B'Unchecked_Access);
      Work     : Real_Array (0 .. I.Equilibrium_Ions_Work_Len (1, 3) - 1);
      O        : constant Options := (F.Sqrt (Long_Float'Model_Epsilon), 200);
      R        : Equilibrium;
      P        : constant Long_Float := Number (Field (Table, Row, "p"));
      X        : constant Long_Float := Number (Field (Table, Row, "x"));
      N0       : constant Long_Float := Number (Field (Table, Row, "n0"));
      Tol      : constant Long_Float := Number (Field (Table, Row, "tol64"));
   begin
      for Warm in Boolean loop
         declare
            N : Real_Array :=
              (if Warm
               then Real_Array'[B (0), X, X]
               else Real_Array'[0.0, 0.0, 0.0]);
            E : constant Status :=
              I.Equilibrium_Ions_TP (S, Charges, 2, 1000.0, P, O, N, Work, R);
         begin
            Assert (E.Kind = Success, Error_Text (E));
            Assert (abs (N (0) - N0) <= Tol * B (0), "neutral replay");
            Assert (abs (N (1) - X) <= Tol * X, "ion replay");
            Assert (abs (N (2) - X) <= Tol * X, "electron replay");
            Assert (abs (R.N_Total - B (0) - X) <= Tol * B (0), "total");
         end;
      end loop;
   end Replay_Row;

   procedure Bad_Inputs;
   procedure Bad_Inputs is
      Neutral : aliased Constant_Species := (G => 0.0);
      B       : aliased constant Real_Array := [1.0];
      Species : aliased constant Thermo_Array :=
        [Neutral'Unchecked_Access,
         Neutral'Unchecked_Access,
         Neutral'Unchecked_Access];
      S       : constant D.System :=
        (Species'Unchecked_Access,
         Formula'Unchecked_Access,
         B'Unchecked_Access);
      N       : Real_Array := [0.0, 0.0, 0.0];
      W       : Real_Array (0 .. I.Equilibrium_Ions_Work_Len (1, 3) - 1);
      R       : Equilibrium;
      O       : constant Options := (F.Sqrt (Long_Float'Model_Epsilon), 200);
      procedure Bad (C : Real_Array; Electron : Natural; Field : String);
      procedure Bad (C : Real_Array; Electron : Natural; Field : String) is
         E : constant Status :=
           I.Equilibrium_Ions_TP (S, C, Electron, 1000.0, 1.0, O, N, W, R);
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Field, Field);
      end Bad;
   begin
      Bad ([0.0, 1.0], 2, "charges");
      Bad ([0.0, 0.5, -1.0], 2, "charges");
      Bad ([0.0, 0.0, -1.0], 2, "charges");
      Bad (Charges, 3, "electron");
      Bad (Charges, 1, "electron");
      declare
         E : constant Status :=
           I.Equilibrium_Ions_TP
             (S, Charges, 2, 1000.0, 1.0, O, N, W (0 .. 10), R);
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = "work", "work");
      end;
   end Bad_Inputs;

   procedure Run is
      Table : constant Fixture_Table :=
        Read ("tests/data/equilibrium_ions.tsv");
   begin
      Assert (not Table.Rows.Is_Empty, "ion rows");
      Assert (I.Equilibrium_Ions_Work_Len (1, 3) = 54, "workspace bound");
      for Row of Table.Rows loop
         Replay_Row (Table, Row);
      end loop;
      Bad_Inputs;
   end Run;
end Ions_Tests;
