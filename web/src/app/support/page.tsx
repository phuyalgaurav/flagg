import type { Metadata } from "next";
import Link from "next/link";
import { Route, UserRound, Wallet } from "lucide-react";

export const metadata: Metadata = {
  title: "Support",
  description: "Find help with Flagg routing, Google sign-in, wallet orders, and prepaid passes.",
  alternates: { canonical: "/support" },
};

const groups = [
  {
    id: "routing", name: "Getting into a match", Icon: Route,
    questions: [
      {
        question: "Can I use Flagg with my game?",
        answer: <>Find your game in the <Link href="/games">game library</Link> and check whether Flagg supports it. The <Link href="/downloads">downloads page</Link> shows which apps you can get today.</>,
      },
      {
        question: "What can Flagg improve?",
        answer: <>Flagg looks for a faster path to supported game servers. Results depend on your internet provider, game server and network conditions. When you see a pre-match reading in the app, it measures a test connection. Your in-game ping can differ.</>,
      },
      {
        question: "What counts toward my free hour?",
        answer: <>Your free time is for sessions carried by Flagg. Setup and connection checks leave your balance intact, and if there’s no clear improvement, your regular connection stays in place and you keep your minutes.</>,
      },
      {
        question: "What traffic will Flagg route?",
        answer: <>Windows profiles apply to approved game processes, Android profiles apply to the selected game app, and iOS profiles apply to approved destinations. See the <Link href="/games">game library</Link> for each profile.</>,
      },
    ],
  },
  {
    id: "account-help", name: "Google sign-in and account", Icon: UserRound,
    questions: [
      {
        question: "How do I access my Flagg account?",
        answer: <>Choose <a href="/platform/sign-in/">Sign in</a> and use your Google account. Use the same Google account on later visits to find your passes and receipts.</>,
      },
      {
        question: "I opened the wrong Google account. What should I do?",
        answer: <>Open <a href="/platform/account/">your account</a>, sign out, then sign in with the Google account you used for your Flagg orders.</>,
      },
    ],
  },
  {
    id: "billing", name: "Passes and wallet payments", Icon: Wallet,
    questions: [
      {
        question: "Will my pass renew automatically?",
        answer: <>You pay once for each pass. Buy another whenever you want more time. See <Link href="/pricing">pricing</Link> for durations and wallet availability.</>,
      },
      {
        question: "What should I do if a payment is pending?",
        answer: <>Open the order in <a href="/platform/account/">your account</a> and select <strong>Check wallet status</strong>. The pass appears after Flagg verifies the payment with the provider. If your bank or wallet shows a debit and the order stays pending, contact support with your order ID before paying again.</>,
      },
      {
        question: "Where are my receipts?",
        answer: <>Open <a href="/platform/account/receipts/">Receipts</a> for verified wallet payments and their current refund status.</>,
      },
    ],
  },
];

export default function SupportPage() {
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Flagg support</h1>
        <p>Get help starting your free hour, signing in, or finding a payment.</p>
      </header>
      <div className="support-layout">
        <nav aria-label="Support topics" className="panel support-topics">
          {groups.map(({ id, name, Icon }) => (
            <a key={id} href={"#" + id}><Icon size={19} aria-hidden="true" /> {name}</a>
          ))}
        </nav>
        <div className="support-answers">
          {groups.map(({ id, name, questions }) => (
            <section id={id} aria-labelledby={id + "-heading"} key={id}>
              <h2 id={id + "-heading"}>{name}</h2>
              {questions.map(({ question, answer }) => (
                <details className="faq-item" key={question}>
                  <summary>{question}</summary>
                  <p>{answer}</p>
                </details>
              ))}
            </section>
          ))}
        </div>
      </div>
    </div>
  );
}
