import type { Messages } from "../types";

export const fr: Messages = {
  proofTitle: "Preuve i18n côté client",
  proofDescription:
    "Choix FR/AR par utilisateur avec sens d’écriture, sans préfixe de route et compatible avec l’export statique.",
  languageLabel: "Langue",
  currentLocaleLabel: "Langue active",
  directionLabel: "Sens d’écriture",
  directionLtrLabel: "Gauche à droite (LTR)",
  directionRtlLabel: "De droite à gauche (RTL)",
  formatsSectionLabel: "Exemples de formats",
  amountLabel: "Montant",
  dateLabel: "Date",
  quantityLabel: "Quantité",
  mixedTextLabel: "Texte mixte",
  sampleAmount: "12 500 DA",
  sampleDate: "23/12/2026",
  sampleQuantity: "1 250 m²",
  sampleMixedText: "Dibond 3mm",
  persistenceNote:
    "Le choix de l’utilisateur est enregistré localement sur cet appareil.",
  probeSectionLabel: "Commande Tauri typée",
  probeDescription:
    "Appel d’une commande d’exemple via les liaisons générées et un adaptateur de service.",
  probeInputLabel: "Message",
  probeSubmitLabel: "Tester la commande",
  probeIdleLabel: "Aucun appel effectué.",
  probeRunningLabel: "Appel en cours…",
  probeResultMessageLabel: "Message renvoyé",
  probeResultCharCountLabel: "Nombre de caractères",
  probeErrorLabel: "Erreur",
  probeUnavailableMessage: "Commande indisponible hors de l’application Tauri.",
};
