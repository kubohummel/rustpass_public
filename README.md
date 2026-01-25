# Rustpass –  návod na spustenie

Náš projekt obsahuje deploy cez `deploy.sh`.

Pred spustením si premenujte config.example.json na config.json a upravte ho podľa vašich potrieb.

---

### Deploy so seednutými dátami

Ak chcete spustiť aplikáciu so seed dátami:

```bash
./deploy.sh deploy-seed
./deploy.sh deploy
```
### Deploy bez seed dát

```bash
./deploy.sh deploy
```


./deploy.sh sa spýta na iniciálneho používateľa – je potrebné ho vyplniť. Hashovanie hesla trvá dlhšie, tak vydržte pls.
Týmto používateľom sa potom prihlasuje do aplikácie. 


Frontend:  http://localhost:8080
Backend:   https://localhost:8888