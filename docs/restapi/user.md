# Users

## Get all User

```bash
GET /user/list
```

Response:

```bash
Status: 200 OK
----
[
 {
  "id": "509436247274160129",
  "email": "john@example.com",
  "created_at": ""2019-12-16T08:12:27"
 }
]
```

## Get a single user

```bash
GET /user/list/:id
```

Query Params:

| Name  | Type   | Description             |
| ----- | ------ | ----------------------- |
| id    | int    | The user id of the user |
| email | string | The email of the user   |

Response:

```bash
Status: 200 OK
----
 {
  "id": "509436247274160129",
  "email": "john@example.com",
  "created_at": ""2019-12-16T08:12:27"
 }
```

## Create user

```bash
POST /user/add
```

Request body:

| Name  | Type   | Description           |
| ----- | ------ | --------------------- |
| email | string | The email of the user |

Response:

```bash
Status: 201 CREATED
----
 {
  "id": "509436247274160129",
  "email": "john@example.com",
  "created_at": "2019-12-05 16:26:44.757773"
 }
```

## Edit user

```bash
PUT /user/edit/:id
```

Request body:

| Name  | Type   | Description           |
| ----- | ------ | --------------------- |
| email | string | The email of the user |

Response:

```bash
Status: 200 OK
----
 {
  "email": "john@example.com",
 }
```

## Delete user

```bash
DELETE /user/delete/:id
```

Response:

```bash
Status: 204 NO CONTENT
```
