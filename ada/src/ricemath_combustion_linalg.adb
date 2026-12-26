with Ricemath_Combustion_Floats;

package body Ricemath_Combustion_Linalg is
   use Ricemath_Combustion;
   package F is new Ricemath_Combustion_Floats (Real);
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   procedure Swap_Rows
     (N : Natural; A, B : in out Data.Real_Array; K, P : Natural);

   procedure Eliminate
     (N : Natural; A, B : in out Data.Real_Array; K : Natural);

   procedure Swap_Rows
     (N : Natural; A, B : in out Data.Real_Array; K, P : Natural)
   is
      Temp : Real;
   begin
      for J in 0 .. N - 1 loop
         Temp := A (A'First + K * N + J);
         A (A'First + K * N + J) := A (A'First + P * N + J);
         A (A'First + P * N + J) := Temp;
      end loop;
      Temp := B (B'First + K);
      B (B'First + K) := B (B'First + P);
      B (B'First + P) := Temp;
   end Swap_Rows;

   procedure Eliminate
     (N : Natural; A, B : in out Data.Real_Array; K : Natural)
   is
      Factor : Real;
   begin
      for I in K + 1 .. N - 1 loop
         Factor := A (A'First + I * N + K) / A (A'First + K * N + K);
         for J in K .. N - 1 loop
            A (A'First + I * N + J) :=
              A (A'First + I * N + J) - Factor * A (A'First + K * N + J);
         end loop;
         B (B'First + I) := B (B'First + I) - Factor * B (B'First + K);
      end loop;
   end Eliminate;

   function Solve_Dense
     (N : Natural; A, B : in out Data.Real_Array) return Status
   is
      Best, Temp, Sum : Real;
      P               : Natural;
   begin
      if N = 0
        or else A'Length / N /= N
        or else A'Length mod N /= 0
        or else (for some V of A => not F.Is_Finite (V))
      then
         return Invalid ("a", "must hold n * n finite values, n at least 1");
      end if;
      if B'Length /= N or else (for some V of B => not F.Is_Finite (V)) then
         return Invalid ("b", "must hold n finite values");
      end if;
      for K in 0 .. N - 1 loop
         Best := 0.0;
         P := K;
         for I in K .. N - 1 loop
            Temp := abs A (A'First + I * N + K);
            if Temp > Best then
               Best := Temp;
               P := I;
            end if;
         end loop;
         if Best = 0.0 then
            return (Singular, 0, 0, "", "");
         end if;
         if P /= K then
            Swap_Rows (N, A, B, K, P);
         end if;
         Eliminate (N, A, B, K);
      end loop;
      for K in reverse 0 .. N - 1 loop
         Sum := B (B'First + K);
         for J in K + 1 .. N - 1 loop
            Sum := Sum - A (A'First + K * N + J) * B (B'First + J);
         end loop;
         B (B'First + K) := Sum / A (A'First + K * N + K);
      end loop;
      return (Success, 0, 0, "", "");
   end Solve_Dense;
end Ricemath_Combustion_Linalg;
