with Fixture_Support;
with Ricemath_Combustion;
with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Equilibrium_TP;

package body Solver_Tests is
   use Fixture_Support;
   use Ricemath_Combustion;
   generic
      type Real is digits <>;
   procedure Check (File_Name : String);
   procedure Check (File_Name : String) is
      package D is new Numerics (Real);
      package F is new Ricemath_Combustion_Floats (Real);
      package L is new Ricemath_Combustion_Linalg (Real, D);
      use D;
      Table         : constant Fixture_Table := Read (File_Name);
      Species_Table : constant Fixture_Table :=
        Read ("tests/fixtures/species.tsv");
      type Species_Data is new Thermo with record
         Bounds    : Real_Array (0 .. 2);
         Low, High : Real_Array (1 .. 7);
      end record;
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Real);
      procedure Bounds (S : Thermo'Class; Lo, Hi : out Real) is
      begin
         Lo := Species_Data (S).Bounds (0);
         Hi := Species_Data (S).Bounds (2);
      end Bounds;
      function Gibbs
        (S : Thermo'Class; T : Real; Value : out Real) return Status;
      function Gibbs
        (S : Thermo'Class; T : Real; Value : out Real) return Status
      is
         Sp : constant Species_Data := Species_Data (S);
         A  : constant Real_Array :=
           (if T <= Sp.Bounds (1) then Sp.Low else Sp.High);
      begin
         Value :=
           A (1)
           * (1.0 - F.Ln (T))
           - T
             * (A (2)
                / 2.0
                + T * (A (3) / 6.0 + T * (A (4) / 12.0 + T * (A (5) / 20.0))))
           + A (6) / T
           - A (7);
         return (Success, 0, 0, "", "");
      end Gibbs;
      package E is new
        Ricemath_Combustion_Equilibrium_TP (Real, D, Bounds, Gibbs);
      function List (Text : String) return Real_Array;
      function List (Text : String) return Real_Array is
         Parts  : constant Fields := Split (Text, ',');
         Values : Real_Array (0 .. Natural (Parts.Length) - 1);
      begin
         if Text = "" then
            return Real_Array'(1 .. 0 => 0.0);
         end if;
         for I in Values'Range loop
            Values (I) := Real (Number (Parts.Element (I + 1)));
         end loop;
         return Values;
      end List;
      function Input (Row : Fields; Key : String) return String;
      function Input (Row : Fields; Key : String) return String is
      begin
         for Pair of Split (Field (Table, Row, "inputs"), ';') loop
            declare
               Parts : constant Fields := Split (Pair, '=');
            begin
               if Parts.First_Element = Key then
                  return Parts.Last_Element;
               end if;
            end;
         end loop;
         raise Fixture_Error with "missing input " & Key;
      end Input;
      function Error_Name (S : Status) return String;
      function Error_Name (S : Status) return String is
      begin
         case S.Kind is
            when Success        =>
               return "-";

            when Invalid_Input  =>
               return "InvalidInput:" & S.Name;

            when Out_Of_Range   =>
               return "OutOfRange:" & S.Name;

            when No_Solution    =>
               return "NoSolution";

            when No_Convergence =>
               return "NoConvergence";

            when Singular       =>
               return "Singular";
         end case;
      end Error_Name;
      function Observe (S : Status; Value : Real) return Observation;
      function Observe (S : Status; Value : Real) return Observation is
         Name : constant String := Error_Name (S);
      begin
         return (Name'Length, Long_Float (Value), Name);
      end Observe;
      function TP_Row (Row : Fields) return Observation;
      function TP_Row (Row : Fields) return Observation is
         Names    : constant Fields := Split (Input (Row, "species"), ',');
         Elements : constant Fields := Split (Input (Row, "elements"), ',');
         Count    : constant Natural := Natural (Names.Length);
         type Species_Array is
           array (Natural range <>) of aliased Species_Data;
         Objects  : Species_Array (0 .. Count - 1);
         Sp       : aliased Thermo_Array := [0 .. Count - 1 => null];
         B        : aliased constant Real_Array := List (Input (Row, "b"));
         Formula  : aliased Real_Array :=
           [0 .. Count * Natural (Elements.Length) - 1 => 0.0];
         N        : Real_Array (Objects'Range) := [others => 0.0];
         Work     :
           Real_Array (0 .. E.Equilibrium_Work_Len (B'Length, Count) - 1);
         O        : Options := (F.Sqrt (F.Epsilon), 200);
         Result   : Equilibrium;
         Variant  : constant String := Field (Table, Row, "variant");
         Index    : constant String := Field (Table, Row, "index");
      begin
         for J in Objects'Range loop
            for Raw of Species_Table.Rows loop
               if Field (Species_Table, Raw, "name") = Names.Element (J + 1)
               then
                  Objects (J).Bounds := List (Field (Species_Table, Raw, "t"));
                  declare
                     Coef : constant Fields :=
                       Split (Field (Species_Table, Raw, "coef"), '|');
                  begin
                     Objects (J).Low := List (Coef.First_Element);
                     Objects (J).High := List (Coef.Last_Element);
                  end;
                  for Atom of
                    Split (Field (Species_Table, Raw, "formula"), ',')
                  loop
                     declare
                        Pair : constant Fields := Split (Atom, ':');
                     begin
                        for K in 1 .. Natural (Elements.Length) loop
                           if Pair.First_Element = Elements.Element (K) then
                              Formula ((K - 1) * Count + J) :=
                                Real (Number (Pair.Last_Element));
                           end if;
                        end loop;
                     end;
                  end loop;
               end if;
            end loop;
            Sp (J) := Objects (J)'Unchecked_Access;
         end loop;
         --  System::new rejects bad setup before the Rust TP call.
         if (for some V of B => not F.Is_Finite (V) or else V < 0.0)
           or else (for all V of B => V = 0.0)
         then
            return Observe ((Invalid_Input, 1, 0, "b", ""), 0.0);
         end if;
         if Variant = "short_formula" then
            return Observe ((Invalid_Input, 7, 0, "formula", ""), 0.0);
         end if;
         if Variant = "max_iter_1" then
            O.Max_Iter := 1;
         end if;
         declare
            S     : constant D.System :=
              (Sp'Unchecked_Access,
               Formula'Unchecked_Access,
               B'Unchecked_Access);
            Error : constant Status :=
              E.Equilibrium_TP
                (S,
                 Real (Number (Input (Row, "t"))),
                 Real (Number (Input (Row, "p_ratio"))),
                 O,
                 N (0 .. N'Last - Boolean'Pos (Variant = "short_n")),
                 Work (0 .. Work'Last - Boolean'Pos (Variant = "short_work")),
                 Result);
         begin
            if Error.Kind /= Success then
               return Observe (Error, 0.0);
            elsif Index = "n_total" then
               return Observe (Error, Result.N_Total);
            else
               return
                 Observe
                   (Error,
                    N
                      (Names.Find_Index (Index (Index'First + 2 .. Index'Last))
                       - 1));
            end if;
         end;
      end TP_Row;
      function Evaluate (Row : Fields) return Observation;
      function Evaluate (Row : Fields) return Observation is
         Fn    : constant String := Field (Table, Row, "function");
         Index : constant String := Field (Table, Row, "index");
      begin
         if Fn = "equilibrium_work_len" then
            return
              (1,
               Long_Float
                 (E.Equilibrium_Work_Len
                    (Natural'Value (Input (Row, "n_elements")),
                     Natural'Value (Input (Row, "n_species")))),
               "-");
         elsif Fn = "solve_dense" then
            declare
               A : Real_Array := List (Input (Row, "a"));
               B : Real_Array := List (Input (Row, "b"));
               S : constant Status :=
                 L.Solve_Dense (Natural'Value (Input (Row, "size")), A, B);
            begin
               return
                 Observe
                   (S,
                    (if S.Kind = Success
                     then
                       B
                         (Natural'Value
                            (Index (Index'First + 2 .. Index'Last)))
                     else 0.0));
            end;
         end if;
         return TP_Row (Row);
      end Evaluate;
   begin
      Replay (Table, "solve_dense", Real'Machine_Mantissa, Evaluate'Access);
      Replay
        (Table,
         "equilibrium_work_len",
         Real'Machine_Mantissa,
         Evaluate'Access);
      Replay (Table, "equilibrium_tp", Real'Machine_Mantissa, Evaluate'Access);
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
   procedure Run is
   begin
      Double ("tests/fixtures/cases.tsv");
      Single ("tests/fixtures/cases_f32.tsv");
   end Run;
end Solver_Tests;
