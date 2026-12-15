with AUnit.Test_Fixtures;

package Combustion_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches_Cargo (Item : in out Fixture);
   procedure Error_Texts (Item : in out Fixture);
   procedure Numeric_Types (Item : in out Fixture);
end Combustion_Tests;
