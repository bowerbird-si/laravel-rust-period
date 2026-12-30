# Calendar arithmetic

A period stores both endpoints and their inclusion flags. Compare instants at
microsecond precision. Keep each endpoint’s location for calendar arithmetic.

Add years and months by moving to the first of the target month and restoring the
original day offset. This makes 31 January plus one month overflow into March.
Apply elapsed clock time afterwards. Round calendar boundaries independently
when an offset change skips midnight.

Use lazy iteration for generated ranges and splits. Reject non-advancing steps.
Use native collections for a sequence already held by the caller. Bound the total
number of intermediate periods visited during repeated subtraction.
