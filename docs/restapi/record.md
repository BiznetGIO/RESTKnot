# Records

## Get all Record

```bash
GET /record/list
```

Response:

```bash
Status: 200 OK
----
[
   {
      "id": 512565507407773697,
      "owner": "@",
      "rdata": "10 mail.example.com.",
      "zone": "example.com",
      "type": "MX",
      "ttl": "7200"
   }
]
```

## Get a single record

```bash
GET /record/list/:id
```

Response:

```bash
Status: 200 OK
----
 {
      "id": 512565507407773697,
      "owner": "@",
      "rdata": "10 mail.example.com.",
      "zone": "example.com",
      "type": "MX",
      "ttl":"ttl": "7200"
 }
```

## Create record

> [!WARNING]
> You can't have multiple records with the same content

```bash
POST /record/add
```

Request body:

<table>
<thead>
<tr>
<th>Name</th>
<th>Type</th>
<th>Description</th>
</tr>
</thead>
<tbody>
<tr>
<td>zone</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The zone name</p>
</blockquote></td>
</tr>
<tr>
<td>owner</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The owner of the record</p>
</blockquote></td>
</tr>
<tr>
<td>rtype</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The record type</p>
</blockquote></td>
</tr>
<tr>
<td>rdata</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The record RDATA</p>
</blockquote></td>
</tr>
<tr>
<td>ttl</td>
<td><blockquote>
<p>int</p>
</blockquote></td>
<td><blockquote>
<p>The choice of preserved tll values</p>
</blockquote></td>
</tr>
</tbody>
</table>

Response:

```bash
Status: 201 CREATED
----
 {
      "id": 512565507407773697,
      "owner": "@",
      "rdata": "10 mail.example.com.",
      "zone": "example.com",
      "type":  "MX",
      "ttl": "ttl": "7200"
 }
```

## Edit record

> [!NOTE]
> It’s necessary to increase SOA serial if you make any change to the record
> that contains serial.

```bash
PUT /record/edit/:id
```

Request body:

<table>
<thead>
<tr>
<th>Name</th>
<th>Type</th>
<th>Description</th>
</tr>
</thead>
<tbody>
<tr>
<td>zone</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The zone name</p>
</blockquote></td>
</tr>
<tr>
<td>owner</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The owner of the record</p>
</blockquote></td>
</tr>
<tr>
<td>rtype</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The record type</p>
</blockquote></td>
</tr>
<tr>
<td>rdata</td>
<td><blockquote>
<p>string</p>
</blockquote></td>
<td><blockquote>
<p>The record RDATA</p>
</blockquote></td>
</tr>
<tr>
<td>ttl</td>
<td><blockquote>
<p>int</p>
</blockquote></td>
<td><blockquote>
<p>The choice of preserved tll values</p>
</blockquote></td>
</tr>
</tbody>
</table>

Response:

```bash
Status: 200 OK
----
{
      "id": 512565507407773697,
      "owner": "@",
      "rdata": "10 mail.example.com.",
      "zone": "example.com",
      "type": "MX",
      "ttl": "7200"
 }
```

## Delete record

```bash
DELETE /record/delete/:id
```

Response:

```bash
Status: 204 NO CONTENT
```
