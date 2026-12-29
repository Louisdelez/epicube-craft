// Le même clignotant, instruction par instruction : la lampe du bout de l'ordinateur en cartes.
const PORTE = 0xFF10
const COMPTE = 2            // à côté : des millisecondes, qui descendent toutes seules

  charge r1, PORTE
  charge r2, 1
  charge r3, 1
tour:
  mets r2, [r1]
  oux r2, r2, r3
  charge r4, 500
  mets r4, [r1 + COMPTE]
attends:
  lis r4, [r1 + COMPTE]
  si_non r4, attends
  saute tour
