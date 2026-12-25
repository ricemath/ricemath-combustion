with Ricemath_Combustion_Floats;
with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Mixture;
with Ricemath_Combustion_Equilibrium_TP;
with Ricemath_Combustion_Rocket_Finite_Area;

package body Finite_Area_Tests is
   use Fixture_Support;
   use Ricemath_Combustion;

   generic
      type Real is digits <>;
      File_Name : String;
   package Checks is
      procedure Run;
   end Checks;

   package body Checks is
      package D is new Numerics (Real);
      use D;
      type Species_Data is new Thermo with record
         Low, High : Real_Array (1 .. 7);
      end record;
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Real);
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Real) is
         pragma Unreferenced (S);
      begin
         Lo := 100.0;
         Hi := 6000.0;
      end Bounds;
      package F is new Ricemath_Combustion_Floats (Real);
      function Ln (X : Real) return Real renames F.Ln;
      function Property
        (S : Thermo'Class; T : Real; Value : out Real; Kind : Natural)
         return Status;
      function Property
        (S : Thermo'Class; T : Real; Value : out Real; Kind : Natural)
         return Status
      is
         Sp : constant Species_Data := Species_Data (S);
         A  : constant Real_Array := (if T <= 1000.0 then Sp.Low else Sp.High);
         function Term (I : Positive) return Real
         is (A (I)
             / Real
                 (case Kind is
                    when 0      => 1,
                    when 1      => I,
                    when 2      => I - 1,
                    when others => I * (I - 1)));
      begin
         Value := 0.0;
         if T < 100.0 or else T > 6000.0 then
            return (Out_Of_Range, 1, 0, "t", "");
         end if;
         Value := Term (5);
         for I in reverse 2 .. 4 loop
            Value := Term (I) + T * Value;
         end loop;
         Value :=
           (case Kind is
              when 0      => A (1) + T * Value,
              when 1      => A (1) + T * Value + A (6) / T,
              when 2      => A (1) * Ln (T) + T * Value + A (7),
              when others =>
                A (1) * (1.0 - Ln (T)) - T * Value + A (6) / T - A (7));
         return (Success, 0, 0, "", "");
      end Property;
      function Gibbs (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 3));
      function H (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 1));
      function Entropy (S : Thermo'Class; T : Real; V : out Real) return Status
      is (Property (S, T, V, 2));
      package FA is new
        Ricemath_Combustion_Rocket_Finite_Area
          (Real,
           D,
           Bounds,
           Gibbs,
           H,
           Entropy);
      package M is new
        Ricemath_Combustion_Mixture (Real, D, Bounds, H, H, Entropy);
      package E is new
        Ricemath_Combustion_Equilibrium_TP (Real, D, Bounds, Gibbs);
      Table : constant Fixture_Table := Read (File_Name);

      procedure Run is
         Rows : Natural := 0;
      begin
         for Row of Table.Rows loop
            declare
               Mode       : constant Natural :=
                 Natural'Value (Field (Table, Row, "mode"));
               Count      : constant Natural := (if Mode = 1 then 2 else 1);
               A          : constant Real_Array (1 .. 7) :=
                 [3.5, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0];
               B          : constant Real_Array (1 .. 7) :=
                 [4.0, 0.0002, 0.0, 0.0, 0.0, 1000.0, -3.0];
               Plain      : constant Real_Array (1 .. 7) :=
                 [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
               Objects    : array (0 .. Count - 1) of aliased Species_Data :=
                 (if Mode = 1
                  then [(A, A), (B, B)]
                  else [0 => (Plain, Plain)]);
               Sp         : aliased Thermo_Array :=
                 [0 .. Count - 1 => null];
               Formula    : aliased Real_Array :=
                 [0 .. Count - 1 => 1.0];
               Totals     : aliased Real_Array := [0 => 1.0];
               Mass       : constant Real_Array (0 .. Count - 1) :=
                 [others => 0.028];
               NI, NC, NE : Real_Array (0 .. Count - 1) := [others => 0.0];
               Work       :
                 Real_Array (0 .. E.Equilibrium_Work_Len (1, Count) - 1);
               Result     : FA.Finite_Area_Rocket;
               Args       : constant FA.Finite_Area_Input :=
                 (H_R        => Real (Number (Field (Table, Row, "h_r"))),
                  Pinj_Ratio => Real (Number (Field (Table, Row, "pinj"))),
                  Pinj_Pe    => Real (Number (Field (Table, Row, "pinj_pe"))),
                  Ac_At      => Real (Number (Field (Table, Row, "area"))));
            begin
               for J in Objects'Range loop
                  Sp (J) := Objects (J)'Unchecked_Access;
               end loop;
               declare
                  Sys    : constant D.System :=
                    (Sp'Unchecked_Access,
                     Formula'Unchecked_Access,
                     Totals'Unchecked_Access);
                  Err    : constant Status :=
                    FA.Rocket_Finite_Area
                      (Sys, Mass, Args, NI, NC, NE, Work, Result);
                  Oracle : constant Fields :=
                    Split (Field (Table, Row, "o"), ',');
                  Rtol   : constant Long_Float :=
                    Number (Field (Table, Row, "rtol"));
                  Actual : constant array (1 .. 21) of Real :=
                    [Result.Injector.T,
                     Result.Injector.P_Ratio,
                     Result.Injector.Velocity,
                     Result.Injector.N_Total,
                     Result.Combustor.T,
                     Result.Combustor.P_Ratio,
                     Result.Combustor.Velocity,
                     Result.Combustor.N_Total,
                     Result.P_Inf_Ratio,
                     Result.Rocket.T_Chamber,
                     Result.Rocket.T_Throat,
                     Result.Rocket.Pt_Pc,
                     Result.Rocket.T_Exit,
                     Result.Rocket.Velocity_Exit,
                     Result.Rocket.Area_Ratio,
                     Result.Rocket.Cstar,
                     Result.Rocket.Cf,
                     Result.Rocket.Isp_Vacuum,
                     (if Count > 1 then NI (1) else 0.0),
                     (if Count > 1 then NC (1) else 0.0),
                     (if Count > 1 then NE (1) else 0.0)];
               begin
                  if Err.Kind /= Success then
                     raise Fixture_Error
                       with
                         "finite area row"
                         & Rows'Image
                         & ": "
                         & Error_Text (Err);
                  end if;
                  if Natural (Oracle.Length) /= Actual'Length then
                     raise Fixture_Error with "finite area: field count";
                  end if;
                  for I in Actual'Range loop
                     declare
                        O : constant Long_Float := Number (Oracle.Element (I));
                     begin
                        if abs (Long_Float (Actual (I)) - O)
                          > Rtol * Long_Float'Max (1.0, abs O)
                        then
                           raise Fixture_Error
                             with
                               "finite area row"
                               & Rows'Image
                               & " index"
                               & I'Image
                               & ": replay failed";
                        end if;
                     end;
                  end loop;
               end;
            end;
            Rows := Rows + 1;
         end loop;
         if Rows /= 20 then
            raise Fixture_Error with "finite area: expected 20 rows";
         end if;
      end Run;
   end Checks;
   package Double is new
     Checks (Long_Float, "tests/data/rocket_finite_area.tsv");
   package Single is new
     Checks (Float, "tests/data/rocket_finite_area_f32.tsv");
   procedure Run is
   begin
      Double.Run;
      Single.Run;
   end Run;
end Finite_Area_Tests;
